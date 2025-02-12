use actix_web::web::{Data, Json, Query};
use lemmy_api_common::person::ListBannedPersons;
use lemmy_api_common::{context::LemmyContext, person::BannedPersonsResponse, utils::is_admin};
use lemmy_db_views::structs::{LocalUserView, PersonView};
use lemmy_utils::error::LemmyResult;

pub async fn list_banned_users(
  data: Query<ListBannedPersons>,
  context: Data<LemmyContext>,
  local_user_view: LocalUserView,
) -> LemmyResult<Json<BannedPersonsResponse>> {
  // Make sure user is an admin
  is_admin(&local_user_view)?;

  let page = data.page;
  let limit = data.limit;
  let banned = PersonView::get_banned_paged(&mut context.pool(), page, limit).await?;

  Ok(Json(BannedPersonsResponse { banned }))
}
