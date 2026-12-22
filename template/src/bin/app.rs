use russenger::prelude::*;
use std::env;

use {{project-name}}::routes;

#[tokio::main]
async fn main() -> Result<()> {
    let facebook_api_version = env::var("FACEBOOK_API_VERSION").ok();
    let page_access_token = env::var("PAGE_ACCESS_TOKEN").expect("cannot find 'PAGE_ACCESS_TOKEN'");
    let databbase = {{project-name}}::database().await?;
    App::init(databbase, page_access_token, facebook_api_version, None)
        .await?
        .attach(
            Router::new()
                .add("/", routes::index)
                .add("/register", routes::register)
                .add("/choose-color", routes::choose_color)
                .add("/display-color", routes::display_color),
        )
        .launch()
        .await?;
    Ok(())
}
