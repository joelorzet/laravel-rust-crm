use crate::common::application::errors::service_error::Failure;
use crate::modules::orders::domain::order::{Order, OrderCustomer, OrderState};
use crate::modules::orders::domain::order_item::OrderItem;
use crate::modules::orders::infrastructure::database::entities::order_entity::OrderEntity;
use crate::modules::orders::interfaces::controllers::dtos::order_response_dto::{
    OrderItemResponseDto, OrderResponseDto,
};

pub struct OrderMapper;

impl OrderMapper {
    /// Expects `customer` and `items` to be eager loaded.
    pub fn to_order(entity: &OrderEntity) -> Result<Order, Failure> {
        Ok(Order::from_state(OrderState {
            id: entity.id,
            organization_id: entity.organization_id,
            number: entity.number,
            customer: OrderCustomer {
                id: entity.customer_id,
                name: entity.customer.name.clone(),
            },
            status: entity.status.parse()?,
            items: entity
                .items
                .iter()
                .map(|item| {
                    Ok(OrderItem {
                        product_id: item.product_id,
                        product_name: item.product_name.clone(),
                        unit_price_cents: item.unit_price_cents,
                        quantity: u32::try_from(item.quantity)?,
                    })
                })
                .collect::<Result<_, Failure>>()?,
            created_by: entity.created_by,
            created_at: entity.created_at,
        }))
    }

    pub fn to_response_dto(order: &Order) -> OrderResponseDto {
        let state = order.state();

        OrderResponseDto {
            id: state.id,
            number: state.number,
            customer_id: state.customer.id,
            customer_name: state.customer.name.clone(),
            status: state.status.as_str(),
            next_statuses: order.next_statuses().iter().map(|status| status.as_str()).collect(),
            total_cents: order.total_cents(),
            items: state
                .items
                .iter()
                .map(|item| OrderItemResponseDto {
                    product_id: item.product_id,
                    product_name: item.product_name.clone(),
                    unit_price_cents: item.unit_price_cents,
                    quantity: item.quantity,
                    subtotal_cents: item.subtotal_cents(),
                })
                .collect(),
            created_at: state.created_at,
        }
    }
}
