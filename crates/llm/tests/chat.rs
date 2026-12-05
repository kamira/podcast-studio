//! L1:訊息組成與 `think` 對應(CHG-20261202-01 T3 代決 9;三平台執行)。
//!
//! 契約(`taiwan_ai.py` `chat()`,事實 B):`system` 為空字串時不送;有 system 時為「一則 system + 一則 user」;
//! `think` 有三種值(未指定 / 開 / 關),未指定時不表達任何思考開關(Python 不帶 `think` 欄位)。

use llm::chat::{Message, Role, Think, messages};

#[test]
fn system_空字串不送() {
    assert_eq!(
        messages("寫一段開場白", ""),
        vec![Message {
            role: Role::User,
            content: "寫一段開場白".to_string(),
        }]
    );
}

#[test]
fn 有_system_時為一則_system_加一則_user() {
    assert_eq!(
        messages("寫一段開場白", "你是節目主持人"),
        vec![
            Message {
                role: Role::System,
                content: "你是節目主持人".to_string(),
            },
            Message {
                role: Role::User,
                content: "寫一段開場白".to_string(),
            },
        ]
    );
}

#[test]
fn 只有空白的_system_仍會送出() {
    // Python 以 `if system` 判斷:只有空字串不送,空白字串照送(由範本的 trim 處理)
    assert_eq!(messages("p", " ").len(), 2);
}

#[test]
fn prompt_原樣保留() {
    let m = messages("  前後空白\n", "");
    assert_eq!(m[0].content, "  前後空白\n");
}

#[test]
fn think_三種值與_python_的對應() {
    assert_eq!(Think::from(None), Think::Unset);
    assert_eq!(Think::from(Some(true)), Think::On);
    assert_eq!(Think::from(Some(false)), Think::Off);
    assert_eq!(Option::<bool>::from(Think::Unset), None);
    assert_eq!(Option::<bool>::from(Think::On), Some(true));
    assert_eq!(Option::<bool>::from(Think::Off), Some(false));
    assert_eq!(Think::default(), Think::Unset);
}

#[test]
fn 角色字串與範本用的名稱相同() {
    assert_eq!(Role::System.as_str(), "system");
    assert_eq!(Role::User.as_str(), "user");
}
