use russenger::prelude::*;
use std::env;

async fn hello_world(res: Res, req: Req) -> Result<()> {
    res.send(TextModel::new(&req.user, "Hello World")).await?;
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    let facebook_api_version = env::var("FACEBOOK_API_VERSION").ok();
    let page_access_token = env::var("PAGE_ACCESS_TOKEN").expect("cannot find 'PAGE_ACCESS_TOKEN'");
    let databbase = app::db().await?;
    App::init(databbase, page_access_token, facebook_api_version, None)
        .await?
        .attach(Router::new().add("/", hello_world))
        .launch()
        .await?;
    Ok(())
}
