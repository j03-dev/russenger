use russenger::prelude::*;

use crate::models::User;

pub async fn index(res: Res, req: Req) -> Result<()> {
    res.send(TextModel::new(&req.user, "Hello")).await?;
    let ref conn = req.db.conn;
    match User::get(kwargs!(russenger_user_id = req.user), conn).await? {
        Some(user) => {
            let text = TextModel::new(&req.user, format!("Hello {}", user.username));
            res.send(text).await?;
            res.redirect("/choose-color").await
        }
        None => {
            let text = TextModel::new(&req.user, "Please enter your username");
            res.send(text).await?;
            res.redirect("/register").await
        }
    }
}

pub async fn register(res: Res, req: Req) -> Result<()> {
    let username: String = req.data.get_value()?;
    let ref conn = req.db.conn;
    let user = User {
        russenger_user_id: req.user.clone(),
        username,
        ..Default::default()
    };

    let message = if user.save(conn).await.is_ok() {
        "Success"
    } else {
        "Failed"
    };

    let text = TextModel::new(&req.user, message);
    res.send(text).await?;

    Ok(())
}

pub async fn choose_color(res: Res, req: Req) -> Result<()> {
    let payload = |value: &str| Payload::new("/display-color", Some(Data::new(value)));

    let quick_replies = [
        QuickReply::new("blue", None, payload("blue")),
        QuickReply::new("red", None, payload("red")),
    ];
    let quick_reply_field = QuickReplyModel::new(&req.user, "choose one color", quick_replies);
    res.send(quick_reply_field).await?;
    Ok(())
}

pub async fn display_color(res: Res, req: Req) -> Result<()> {
    let color: String = req.data.get_value()?;
    res.send(TextModel::new(&req.user, &color)).await?;
    index(res, req).await // re-run index: loop
}
