use std::sync::Arc;

use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Redirect, Response},
};
use html::PageError;
use maud::Render;
use model::{ItemId, OrderType};
use su_auth::user::CurrentUser;
use su_axum::{
    deserialize::DeserializeFormUrlEncoded,
    field::{FieldError, FieldErrors, Fields},
    form::{Form, FormRejection},
};

use crate::{HandlerEnv, item, order, rate_limit};

const MAX: i64 = 100_000;

pub struct OrderForm {
    pub item_id: i64,
    pub order_type: OrderType,
    pub batch_price: i64,
    pub batch_size: i64,
    pub total_item_quantity: i64,
}

impl OrderForm {
    fn validate(mut self) -> Result<Self, (&'static str, &'static str)> {
        if self.batch_size < 1
            || self.batch_size > MAX
            || self.total_item_quantity < 1
            || self.total_item_quantity > MAX
        {
            return Err((
                "total_item_quantity",
                "Quantity must be between 1 and 100000",
            ));
        }

        if self.batch_price < 1 || self.batch_price > MAX * self.batch_size {
            return Err(("unit_price", "Unit price must be between 0.01 and 100000"));
        }

        if self.total_item_quantity % self.batch_size != 0 {
            return Err((
                "total_item_quantity",
                "Quantity must be a multiple of the batch size",
            ));
        }

        let divisor = gcd(self.batch_price, self.batch_size);
        self.batch_price /= divisor;
        self.batch_size /= divisor;

        if self.batch_price * 100 % self.batch_size != 0 {
            return Err(("unit_price", "Unit price can have at most 2 decimal places"));
        }

        Ok(self)
    }
}

impl DeserializeFormUrlEncoded for OrderForm {
    fn deserialize(mut fields: Fields) -> Result<Self, FieldErrors> {
        let item_id = fields.required::<i64>("item_id", "must be a number");
        let order_type = fields.required::<OrderType>("type", "must be buy or sell");
        let batch_price = fields.required::<i64>("batch_price", "must be a number");
        let batch_size = fields.required::<i64>("batch_size", "must be a number");
        let total_item_quantity = fields.required::<i64>("total_item_quantity", "must be a number");

        let (
            Some(item_id),
            Some(order_type),
            Some(batch_price),
            Some(batch_size),
            Some(total_item_quantity),
        ) = (
            item_id,
            order_type,
            batch_price,
            batch_size,
            total_item_quantity,
        )
        else {
            return Err(fields.into_error());
        };

        let form = OrderForm {
            item_id,
            order_type,
            batch_price,
            batch_size,
            total_item_quantity,
        };

        form.validate().map_err(|(field, message)| {
            let mut errors = fields.into_error();
            errors.0.push((field, FieldError::Invalid(message)));
            errors
        })
    }
}

pub async fn run(
    State(env): State<Arc<HandlerEnv>>,
    CurrentUser(user): CurrentUser<auth::SqliteBackend>,
    form: Result<Form<OrderForm>, FormRejection>,
) -> Result<Response, PageError> {
    rate_limit::check(&env.place_order_limiter, user.id)?;

    let Form(form) = match form {
        Ok(form) => form,
        Err(FormRejection::InvalidBody { errors, raw_form }) => {
            tracing::info!(
                event = "order_rejected",
                user_id = %user.id,
                reason = %errors,
                "order rejected"
            );
            let Some(item_id) = raw_form
                .get("item_id")
                .and_then(|values| values.first())
                .and_then(|value| value.parse::<i64>().ok())
            else {
                return Err(PageError::new(StatusCode::NOT_FOUND, "Item not found"));
            };
            let Some((item, orders)) =
                item::service::get(&env.database, ItemId::new(item_id)).await?
            else {
                return Err(PageError::new(StatusCode::NOT_FOUND, "Item not found"));
            };
            let page = item::view::ViewItemPage {
                current_user: Some(&user),
                item: &item,
                orders: &orders,
                raw_form: Some(&raw_form),
                errors: Some(&errors),
            };
            return Ok((StatusCode::UNPROCESSABLE_ENTITY, page.render()).into_response());
        }
        Err(_) => return Err(PageError::new(StatusCode::NOT_FOUND, "Item not found")),
    };

    let Some(order_id) = order::service::create(
        &env.database,
        order::repository::CreateOrder {
            user_id: user.id,
            item_id: ItemId::new(form.item_id),
            order_type: form.order_type,
            batch_price: form.batch_price,
            batch_size: form.batch_size,
            total_item_quantity: form.total_item_quantity,
        },
    )
    .await?
    else {
        tracing::info!(
            event = "order_rejected",
            user_id = %user.id,
            item_id = form.item_id,
            reason = "unknown item",
            "order rejected"
        );
        return Err(PageError::new(StatusCode::NOT_FOUND, "Item not found"));
    };

    Ok(Redirect::to(crate::route::OrderViewPath(order_id).to_string()).into_response())
}

fn gcd(mut a: i64, mut b: i64) -> i64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}
