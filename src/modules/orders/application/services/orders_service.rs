use std::collections::HashMap;
use std::sync::Arc;

use serde_json::json;
use uuid::Uuid;

use crate::common::application::errors::service_error::ServiceError;
use crate::common::domain::actor::Actor;
use crate::common::domain::page::Page;
use crate::common::domain::permission::Permission;
use crate::modules::customers::application::repositories::customer_repository::CustomerRepository;
use crate::modules::events::application::repositories::event_publisher_repository::EventPublisher;
use crate::modules::orders::application::repositories::find_orders_criteria::FindOrdersCriteria;
use crate::modules::orders::application::repositories::order_repository::OrderRepository;
use crate::modules::orders::domain::errors::order_error::OrderError;
use crate::modules::orders::domain::order::{Order, OrderCustomer};
use crate::modules::orders::domain::order_item::OrderItem;
use crate::modules::orders::domain::order_line::OrderLine;
use crate::modules::orders::domain::order_status::OrderStatus;
use crate::modules::orders::domain::order_topic::topic_for;
use crate::modules::products::application::repositories::product_repository::ProductRepository;

pub struct OrdersService {
    orders: Arc<dyn OrderRepository>,
    customers: Arc<dyn CustomerRepository>,
    products: Arc<dyn ProductRepository>,
    events: Arc<dyn EventPublisher>,
}

impl OrdersService {
    pub fn new(
        orders: Arc<dyn OrderRepository>,
        customers: Arc<dyn CustomerRepository>,
        products: Arc<dyn ProductRepository>,
        events: Arc<dyn EventPublisher>,
    ) -> Self {
        Self {
            orders,
            customers,
            products,
            events,
        }
    }

    pub async fn find_many(&self, actor: &Actor, criteria: FindOrdersCriteria) -> Result<Page<Order>, ServiceError> {
        actor.authorize(Permission::ViewWorkspace)?;

        let criteria = FindOrdersCriteria {
            organization_id: actor.organization_id,
            ..criteria
        };

        Ok(self.orders.find_many(&criteria).await?)
    }

    pub async fn find_by_id(&self, actor: &Actor, id: Uuid) -> Result<Order, ServiceError> {
        actor.authorize(Permission::ViewWorkspace)?;

        Ok(self
            .orders
            .find_by_id(actor.organization_id, id)
            .await?
            .ok_or(OrderError::NotFound(id))?)
    }

    /// Takes a draft order, copying each product's current name and price onto its line.
    pub async fn create(&self, actor: &Actor, customer_id: Uuid, lines: &[OrderLine]) -> Result<Order, ServiceError> {
        actor.authorize(Permission::ManageOrders)?;

        let customer = self
            .customers
            .find_by_id(actor.organization_id, customer_id)
            .await?
            .ok_or(OrderError::CustomerNotFound(customer_id))?;

        let items = self.priced_items(actor, lines).await?;
        let number = self.orders.next_number(actor.organization_id).await?;
        let customer = OrderCustomer {
            id: customer.id(),
            name: customer.details().name.clone(),
        };

        let order = Order::create(actor.organization_id, number, customer, items, actor.user_id)?;

        Ok(self.orders.create(&order).await?)
    }

    pub async fn change_status(&self, actor: &Actor, id: Uuid, status: OrderStatus) -> Result<Order, ServiceError> {
        actor.authorize(Permission::ManageOrders)?;

        let mut order = self.find_by_id(actor, id).await?;

        if order.status() == status {
            return Ok(order);
        }

        order.move_to(status)?;

        let order = self.orders.save_status(&order).await?;

        if let Some(topic) = topic_for(status) {
            let payload = json!({
                "orderId": order.id().to_string(),
                "number": order.number(),
                "organizationId": actor.organization_id.to_string(),
                "totalCents": order.total_cents(),
            });

            self.events.publish(topic, payload).await?;
        }

        Ok(order)
    }

    async fn priced_items(&self, actor: &Actor, lines: &[OrderLine]) -> Result<Vec<OrderItem>, ServiceError> {
        let ids: Vec<_> = lines.iter().map(|line| line.product_id).collect();
        let products: HashMap<_, _> = self
            .products
            .find_by_ids(actor.organization_id, &ids)
            .await?
            .into_iter()
            .map(|product| (product.id(), product))
            .collect();

        lines
            .iter()
            .map(|line| {
                let product = products
                    .get(&line.product_id)
                    .filter(|product| product.is_orderable())
                    .ok_or_else(|| OrderError::ProductUnavailable(line.product_id.to_string()))?;

                Ok(OrderItem {
                    product_id: product.id(),
                    product_name: product.name().to_owned(),
                    unit_price_cents: product.price_cents(),
                    quantity: line.quantity,
                })
            })
            .collect()
    }
}
