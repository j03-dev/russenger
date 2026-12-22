use russenger::prelude::*;

pub async fn hello_world(res: Res, req: Req) -> Result<()> {
    res.send(TextModel::new(&req.user, "Hello World")).await?;
    Ok(())
}
