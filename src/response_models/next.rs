use super::{
    data::Data,
    payload::Payload,
    quick_replies::{QuickReply, QuickReplyModel},
};

/// Creates a quick-reply message with a "Next" button pointing to `path`.
///
/// The button payload carries `data` advanced to the next page.
#[allow(non_snake_case)]
pub fn NextModel<'n>(sender: &'n str, data: Data, path: &'n str) -> QuickReplyModel<'n> {
    QuickReplyModel::new(
        sender,
        "Navigation",
        vec![QuickReply::new(
            "Next",
            None,
            Payload::new(path, Some(data.next())),
        )],
    )
}
