use async_trait::async_trait;
use laravel::container::singleton;
use laravel::db;
use laravel::model::{Relation, create, update};
use laravel::str::Uuid;

use crate::common::application::errors::service_error::Failure;
use crate::common::domain::page::Page;
use crate::common::infrastructure::database::ordering::ordered;
use crate::modules::orders::application::mappers::order_mapper::OrderMapper;
use crate::modules::orders::application::repositories::find_orders_criteria::{FindOrdersCriteria, OrderSortField};
use crate::modules::orders::application::repositories::order_repository::OrderRepository;
use crate::modules::orders::domain::order::Order;
use crate::modules::orders::infrastructure::database::entities::order_entity::OrderEntity;
use crate::modules::orders::infrastructure::database::entities::order_item_entity::OrderItemEntity;

pub struct OrderPostgresRepository;

#[singleton(as = dyn OrderRepository)]
async fn order_postgres_repository() -> laravel::Result<OrderPostgresRepository> {
    Ok(OrderPostgresRepository)
}

#[async_trait]
impl OrderRepository for OrderPostgresRepository {
    async fn find_by_id(&self, organization_id: Uuid, id: Uuid) -> Result<Option<Order>, Failure> {
        let entity = OrderEntity::query()
            .with((
                OrderEntity::customer,
                OrderEntity::items.query(|items| items.order_by(OrderItemEntity::id.asc())),
            ))
            .filter(OrderEntity::organization_id.eq(organization_id))
            .filter(OrderEntity::id.eq(id))
            .first()
            .await?;

        entity.as_ref().map(OrderMapper::to_order).transpose()
    }

    async fn find_many(&self, criteria: &FindOrdersCriteria) -> Result<Page<Order>, Failure> {
        let query = OrderEntity::query()
            .filter(OrderEntity::organization_id.eq(criteria.organization_id))
            .when_some(criteria.status, |query, status| {
                query.filter(OrderEntity::status.eq(status.as_str()))
            })
            .when_some(criteria.customer_id, |query, customer_id| {
                query.filter(OrderEntity::customer_id.eq(customer_id))
            });

        let total = query.clone().count().await?;
        let entities = query
            .with((
                OrderEntity::customer,
                OrderEntity::items.query(|items| items.order_by(OrderItemEntity::id.asc())),
            ))
            .order_by(match criteria.sort.field {
                OrderSortField::Number => ordered(OrderEntity::number, criteria.sort.direction),
                OrderSortField::Status => ordered(OrderEntity::status, criteria.sort.direction),
                OrderSortField::Total => ordered(OrderEntity::total_cents, criteria.sort.direction),
                OrderSortField::CreatedAt => ordered(OrderEntity::created_at, criteria.sort.direction),
            })
            .order_by(OrderEntity::id.asc())
            .for_page(criteria.page.into(), criteria.limit.into())
            .get()
            .await?;

        Ok(Page {
            items: entities.iter().map(OrderMapper::to_order).collect::<Result<_, _>>()?,
            total: total as u64,
        })
    }

    async fn next_number(&self, organization_id: Uuid) -> Result<i64, Failure> {
        let highest: Option<i64> = OrderEntity::query()
            .filter(OrderEntity::organization_id.eq(organization_id))
            .max(OrderEntity::number)
            .await?;

        Ok(highest.unwrap_or(1000) + 1)
    }

    async fn create(&self, order: &Order) -> Result<Order, Failure> {
        let state = order.state();

        db::transaction(async |_| {
            let entity = create!(OrderEntity {
                id: state.id,
                organization_id: state.organization_id,
                number: state.number,
                customer_id: state.customer.id,
                status: state.status.as_str(),
                total_cents: order.total_cents(),
                created_by: state.created_by,
                created_at: state.created_at,
            })
            .await?;

            for item in &state.items {
                create!(entity.items() {
                    product_id: item.product_id,
                    product_name: &item.product_name,
                    unit_price_cents: item.unit_price_cents,
                    quantity: i32::try_from(item.quantity)?,
                })
                .await?;
            }

            Ok(())
        })
        .await?;

        self.find_by_id(state.organization_id, state.id)
            .await?
            .ok_or_else(|| "the new order could not be read back".into())
    }

    async fn save_status(&self, order: &Order) -> Result<Order, Failure> {
        let state = order.state();
        let mut entity = OrderEntity::find(state.id).await?.ok_or("the order row is missing")?;

        update!(entity {
            status: state.status.as_str(),
        })
        .await?;

        self.find_by_id(state.organization_id, state.id)
            .await?
            .ok_or_else(|| "the order could not be read back".into())
    }
}
