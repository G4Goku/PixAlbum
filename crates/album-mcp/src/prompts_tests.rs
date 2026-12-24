use serde_json::json;

use super::*;

fn tokens(text: &str) -> usize {
    text.len().div_ceil(4)
}

fn rendered(name: &str, args: Value) -> Result<String, String> {
    let args = args.as_object().cloned();
    let result = get(name, args.as_ref())?;
    assert_eq!(result.messages.len(), 1);
    let message = serde_json::to_value(&result.messages[0]).unwrap();
    assert_eq!(message["role"], "user");
    Ok(message["content"]["text"].as_str().unwrap().to_owned())
}

#[test]
fn both_prompts_are_listed_with_their_arguments() {
    let prompts = list();
    let names: Vec<&str> = prompts.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, [DESIGN, REVIEW]);
    let args = |p: &Prompt| -> Vec<(String, bool)> {
        p.arguments
            .iter()
            .flatten()
            .map(|a| (a.name.clone(), a.required == Some(true)))
            .collect()
    };
    assert_eq!(
        args(&prompts[0]),
        [
            ("brief".into(), true),
            ("size".into(), false),
            ("style".into(), false),
            ("event".into(), false),
            ("spreads".into(), false),
        ]
    );
    assert_eq!(args(&prompts[1]), [("album".into(), false)]);
}

#[test]
fn design_album_fills_in_the_brief_and_what_was_given() {
    let text = rendered(
        DESIGN,
        json!({"brief": "A wedding, royal style, focus on family", "style": "royal-heritage", "spreads": 30, "size": " "}),
    )
    .unwrap();
    assert!(
        text.starts_with(
            "Design a PixAlbum album from this brief: A wedding, royal style, focus on family\nStyle: royal-heritage. Spreads: 30.\n"
        ),
        "{text}"
    );
    assert!(!text.contains("Size:"), "a blank option is left out");
    for step in ["status", "mode=overview", "edit", "deliver", "15 or fewer"] {
        assert!(text.contains(step), "{step}: {text}");
    }
    let plain = rendered(DESIGN, json!({"brief": "Birthday"})).unwrap();
    assert!(plain.starts_with("Design a PixAlbum album from this brief: Birthday\nWork in few"));

    assert_eq!(
        rendered(DESIGN, json!({})).unwrap_err(),
        "design_album needs a brief."
    );
    assert_eq!(
        rendered("cull_shoot", json!({})).unwrap_err(),
        "No prompt \"cull_shoot\": design_album or review_album."
    );
}

#[test]
fn review_album_names_the_album_or_the_open_one() {
    let open = rendered(REVIEW, json!({})).unwrap();
    assert!(
        open.starts_with("Review the album open in the app"),
        "{open}"
    );
    assert!(open.contains("Change nothing until the user agrees."));
    let named = rendered(REVIEW, json!({"album": "Anu & Rahul"})).unwrap();
    assert!(
        named.starts_with("Review album \"Anu & Rahul\" (pass album=\"Anu & Rahul\" to each tool)"),
        "{named}"
    );
}

#[test]
fn each_prompt_stays_under_400_tokens() {
    let brief = "Design a 30-spread album for this Kerala wedding, royal style, focus on family: \
                 the grandparents, the cousins and the couple's parents, with the muhurtham and \
                 the sadya as the big moments.";
    let design = rendered(
        DESIGN,
        json!({"brief": brief, "size": "sheet-12x36", "style": "royal-heritage", "event": "wedding-kerala", "spreads": 30}),
    )
    .unwrap();
    assert!(tokens(&design) <= 400, "{} tokens", tokens(&design));
    let review = rendered(REVIEW, json!({"album": "Anu & Rahul"})).unwrap();
    assert!(tokens(&review) <= 400, "{} tokens", tokens(&review));
}
