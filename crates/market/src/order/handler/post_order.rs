use std::sync::Arc;

use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Redirect, Response},
};
use html::PageError;
use model::{ItemId, OrderType};
use su_auth::user::CurrentUser;
use su_axum::{
    deserialize::DeserializeFormUrlEncoded,
    field::{FieldErrors, Fields},
    form::{Form, FormRejection},
};

use crate::{HandlerEnv, item, order};

const MAX: i64 = 100_000;

pub struct OrderForm {
    pub item_id: i64,
    pub order_type: OrderType,
    pub batch_price: i64,
    pub batch_size: i64,
    pub total_item_quantity: i64,
}

impl DeserializeFormUrlEncoded for OrderForm {
    fn deserialize(mut fields: Fields) -> Result<Self, FieldErrors> {
        let item_id = fields.required::<i64>("item_id", "must be a number");
        let order_type = fields.required::<OrderType>("type", "must be buy or sell");
        let batch_price = fields.required::<i64>("batch_price", "must be a number");
        let batch_size = fields.required::<i64>("batch_size", "must be a number");
        let total_item_quantity = fields.required::<i64>("total_item_quantity", "must be a number");

        match (
            item_id,
            order_type,
            batch_price,
            batch_size,
            total_item_quantity,
        ) {
            (
                Some(item_id),
                Some(order_type),
                Some(batch_price),
                Some(batch_size),
                Some(total_item_quantity),
            ) if fields.is_valid() => Ok(OrderForm {
                item_id,
                order_type,
                batch_price,
                batch_size,
                total_item_quantity,
            }),
            _ => Err(fields.into_error())?,
        }
    }
}

pub async fn run(
    State(env): State<Arc<HandlerEnv>>,
    CurrentUser(user): CurrentUser<auth::SqliteBackend>,
    form: Result<Form<OrderForm>, FormRejection>,
) -> Result<Response, PageError> {
    let Ok(Form(form)) = form else {
        tracing::info!(
            event = "order_rejected",
            user_id = user.id.as_i64(),
            reason = "unparseable form",
            "order rejected"
        );
        return Err(PageError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "Enter a type, price and quantity",
        ));
    };

    let (batch_price, batch_size) = match validate(&form) {
        Ok(price) => price,
        Err(message) => {
            tracing::info!(
                event = "order_rejected",
                user_id = user.id.as_i64(),
                item_id = form.item_id,
                reason = message,
                "order rejected"
            );
            let item_id = ItemId::new(form.item_id);
            let Some((item, orders)) = item::service::get(&env.database, item_id).await? else {
                return Err(PageError::new(StatusCode::NOT_FOUND, "Item not found"));
            };
            let page = item::view::show(Some(user), &item, &orders, Some(message));
            return Ok((StatusCode::UNPROCESSABLE_ENTITY, html::render(page)).into_response());
        }
    };

    let Some(order_id) = order::service::create(
        &env.database,
        order::repository::CreateOrder {
            user_id: user.id,
            item_id: ItemId::new(form.item_id),
            order_type: form.order_type,
            batch_price,
            batch_size,
            total_item_quantity: form.total_item_quantity,
        },
    )
    .await?
    else {
        tracing::info!(
            event = "order_rejected",
            user_id = user.id.as_i64(),
            item_id = form.item_id,
            reason = "unknown item",
            "order rejected"
        );
        return Err(PageError::new(StatusCode::NOT_FOUND, "Item not found"));
    };

    Ok(Redirect::to(&format!("/orders/{}", order_id.as_i64())).into_response())
}

fn validate(form: &OrderForm) -> Result<(i64, i64), &'static str> {
    let in_range = |value: i64| (1..=MAX).contains(&value);
    if !in_range(form.batch_price)
        || !in_range(form.batch_size)
        || !in_range(form.total_item_quantity)
    {
        return Err("Price and quantity must be between 1 and 100000");
    }

    if form.total_item_quantity % form.batch_size != 0 {
        return Err("Quantity must be a multiple of the batch size");
    }

    let divisor = gcd(form.batch_price, form.batch_size);
    let batch_price = form.batch_price / divisor;
    let batch_size = form.batch_size / divisor;

    if batch_price * 100 % batch_size != 0 {
        return Err("Unit price can have at most 2 decimal places");
    }

    Ok((batch_price, batch_size))
}

fn gcd(mut a: i64, mut b: i64) -> i64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}
