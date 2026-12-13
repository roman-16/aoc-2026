pub struct Puzzle {
    pub answers: Vec<String>,
    pub articles: String,
    pub complete: bool,
    pub signed_in: bool,
    pub title: Option<String>,
}

pub enum Hint {
    None,
    TooHigh,
    TooLow,
}

pub enum Verdict {
    AlreadySolved,
    Right,
    SignedOut,
    TooSoon { wait: Option<String> },
    Unknown(String),
    Wrong { hint: Hint, wait: Option<String> },
}

pub fn puzzle(html: &str) -> Puzzle {
    Puzzle {
        answers: html
            .split("Your puzzle answer was <code>")
            .skip(1)
            .filter_map(|rest| rest.split_once("</code>"))
            .map(|(answer, _)| decode(answer))
            .collect(),
        articles: html
            .split("<article")
            .skip(1)
            .filter_map(|rest| rest.split_once("</article>"))
            .map(|(article, _)| format!("<article{article}</article>"))
            .collect::<Vec<_>>()
            .join("\n"),
        complete: html.contains("Both parts of this puzzle are complete"),
        signed_in: signed_in(html),
        title: between(html, "<h2>--- Day ", " ---</h2>")
            .and_then(|heading| heading.split_once(": "))
            .map(|(_, title)| decode(title)),
    }
}

pub fn verdict(html: &str) -> Verdict {
    if !signed_in(html) {
        return Verdict::SignedOut;
    }

    let text = between(html, "<article>", "</article>").map_or_else(String::new, plain_text);
    let wait = between(&text, "wait ", " before trying again").map(short_wait);

    if text.contains("That's the right answer") || text.contains("You've finished every puzzle") {
        Verdict::Right
    } else if text.contains("That's not the right answer") {
        let hint = if text.contains("too high") {
            Hint::TooHigh
        } else if text.contains("too low") {
            Hint::TooLow
        } else {
            Hint::None
        };
        Verdict::Wrong { hint, wait }
    } else if text.contains("You gave an answer too recently") {
        Verdict::TooSoon {
            wait: between(&text, "You have ", " left to wait").map(str::to_owned),
        }
    } else if text.contains("You don't seem to be solving the right level") {
        Verdict::AlreadySolved
    } else {
        Verdict::Unknown(text)
    }
}

fn between<'text>(text: &'text str, start: &str, end: &str) -> Option<&'text str> {
    text.split_once(start)?
        .1
        .split_once(end)
        .map(|(inside, _)| inside)
}

fn decode(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

fn plain_text(html: &str) -> String {
    let mut inside_tag = false;
    let text: String = html
        .chars()
        .filter(|character| match character {
            '<' => {
                inside_tag = true;
                false
            }
            '>' => {
                inside_tag = false;
                false
            }
            _ => !inside_tag,
        })
        .collect();
    decode(&text.split_whitespace().collect::<Vec<_>>().join(" "))
}

fn short_wait(phrase: &str) -> String {
    let mut words = phrase.split_whitespace();
    let amount = match words.next() {
        Some("one" | "a") => "1",
        Some(amount) => amount,
        None => return phrase.to_owned(),
    };
    let unit = match words.next() {
        Some(unit) if unit.starts_with("second") => "s",
        Some(unit) if unit.starts_with("minute") => "m",
        Some(unit) if unit.starts_with("hour") => "h",
        _ => return phrase.to_owned(),
    };
    format!("{amount}{unit}")
}

fn signed_in(html: &str) -> bool {
    !html.contains("[Log In]")
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIGNED_IN: &str = "<header><div class=\"user\">Roman</div></header>";

    #[test]
    fn reads_a_solved_puzzle() {
        let html = format!(
            "{SIGNED_IN}<main><article class=\"day-desc\"><h2>--- Day 1: Dusty &amp; Shed ---</h2><p>One</p></article>\
             <p>Your puzzle answer was <code>1084</code>.</p>\
             <article class=\"day-desc\"><h2 id=\"part2\">--- Part Two ---</h2></article>\
             <p>Your puzzle answer was <code>6475</code>.</p><p>Both parts of this puzzle are complete!</p></main>"
        );
        let puzzle = puzzle(&html);

        assert_eq!(puzzle.title.as_deref(), Some("Dusty & Shed"));
        assert_eq!(puzzle.answers, ["1084", "6475"]);
        assert!(puzzle.complete);
        assert!(puzzle.signed_in);
        assert_eq!(puzzle.articles.matches("<article").count(), 2);
    }

    #[test]
    fn notices_a_signed_out_page() {
        let puzzle =
            puzzle("<a href=\"/2026/auth/login\">[Log In]</a><h2>--- Day 3: Gift Shop ---</h2>");

        assert!(!puzzle.signed_in);
        assert_eq!(puzzle.answers, Vec::<String>::new());
        assert_eq!(puzzle.title.as_deref(), Some("Gift Shop"));
    }

    #[test]
    fn reads_verdicts() {
        let reply = |text: &str| {
            verdict(&format!(
                "{SIGNED_IN}<main><article><p>{text}</p></article></main>"
            ))
        };

        assert!(matches!(
            reply("That's the right answer! You are one gold star closer."),
            Verdict::Right
        ));
        assert!(matches!(
            reply("Congratulations! You've finished every puzzle in Advent of Code 2026!"),
            Verdict::Right
        ));
        assert!(matches!(
            reply("That's not the right answer; your answer is too high. Please wait one minute before trying again."),
            Verdict::Wrong { hint: Hint::TooHigh, wait: Some(wait) } if wait == "1m"
        ));
        assert!(matches!(
            reply("That's not the right answer. <a>[Return]</a> Please wait 5 minutes before trying again."),
            Verdict::Wrong { hint: Hint::None, wait: Some(wait) } if wait == "5m"
        ));
        assert!(matches!(
            reply("You gave an answer too recently; you have to wait after submitting an answer before trying again.  You have 5m 23s left to wait."),
            Verdict::TooSoon { wait: Some(wait) } if wait == "5m 23s"
        ));
        assert!(matches!(
            reply("You don't seem to be solving the right level.  Did you already complete it?"),
            Verdict::AlreadySolved
        ));
        assert!(matches!(verdict("[Log In]"), Verdict::SignedOut));
    }
}
