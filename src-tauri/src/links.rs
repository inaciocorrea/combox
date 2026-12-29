use crate::config::ServiceConfig;
use tauri::Url;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetKind {
    WhatsApp,
    Telegram,
    Slack,
}

pub fn resolve_deep_link(raw: &str) -> Option<(TargetKind, String)> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }

    let parsed = Url::parse(trimmed).ok()?;

    // combox://open?url=<encoded>
    if parsed.scheme() == "combox" {
        for (k, v) in parsed.query_pairs() {
            if k == "url" {
                return resolve_deep_link(&v);
            }
        }
        return None;
    }

    // whatsapp://send?phone=55...&text=...
    if parsed.scheme() == "whatsapp" {
        let query = parsed.query().unwrap_or("");
        let target = if query.is_empty() {
            "https://web.whatsapp.com".to_string()
        } else {
            format!("https://web.whatsapp.com/send/?{query}")
        };
        return Some((TargetKind::WhatsApp, target));
    }

    // https://wa.me/5521999999999?text=Oi
    if matches!(parsed.scheme(), "http" | "https") {
        if let Some(host) = parsed.host_str() {
            let host = host.to_ascii_lowercase();
            if host == "wa.me" || host == "api.whatsapp.com" {
                let phone = parsed.path().trim_matches('/');
                let mut params: Vec<(String, String)> = Vec::new();
                if !phone.is_empty() && phone != "send" && phone.chars().all(|c| c.is_ascii_digit()) {
                    params.push(("phone".to_string(), phone.to_string()));
                }
                for (k, v) in parsed.query_pairs() {
                    if !(k == "phone" && params.iter().any(|(pk, _)| pk == "phone")) {
                        params.push((k.into_owned(), v.into_owned()));
                    }
                }
                let mut target = Url::parse("https://web.whatsapp.com/send/").ok()?;
                if !params.is_empty() {
                    target.query_pairs_mut().extend_pairs(params);
                }
                return Some((TargetKind::WhatsApp, target.to_string()));
            }

            if host == "web.whatsapp.com" && parsed.path().starts_with("/send") {
                return Some((TargetKind::WhatsApp, parsed.to_string()));
            }

            if host == "t.me" || host == "telegram.me" {
                let path = parsed.path().trim_matches('/');
                if !path.is_empty() && !path.contains('/') {
                    return Some((
                        TargetKind::Telegram,
                        format!("https://web.telegram.org/k/#@{path}"),
                    ));
                }
            }
        }
    }

    // tg://resolve?domain=username
    if parsed.scheme() == "tg" {
        for (k, v) in parsed.query_pairs() {
            if k == "domain" && !v.trim().is_empty() {
                return Some((
                    TargetKind::Telegram,
                    format!("https://web.telegram.org/k/#@{}", v.trim()),
                ));
            }
        }
        return Some((TargetKind::Telegram, "https://web.telegram.org/k/".to_string()));
    }

    // slack://...
    if parsed.scheme() == "slack" {
        return Some((TargetKind::Slack, "https://app.slack.com/client".to_string()));
    }

    None
}

pub fn find_service_for_kind<'a>(
    services: &'a [ServiceConfig],
    kind: TargetKind,
) -> Option<&'a ServiceConfig> {
    services.iter().filter(|s| s.enabled).find(|s| {
        let icon = s.icon.as_deref().unwrap_or("");
        let url_lower = s.url.to_ascii_lowercase();
        match kind {
            TargetKind::WhatsApp => icon == "whatsapp" || url_lower.contains("whatsapp.com"),
            TargetKind::Telegram => icon == "telegram" || url_lower.contains("telegram.org"),
            TargetKind::Slack => icon == "slack" || url_lower.contains("slack.com"),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_whatsapp_deep_and_web_links() {
        assert_eq!(
            resolve_deep_link("whatsapp://send?phone=5521999999999&text=Oi"),
            Some((
                TargetKind::WhatsApp,
                "https://web.whatsapp.com/send/?phone=5521999999999&text=Oi".to_string()
            ))
        );
        assert_eq!(
            resolve_deep_link("https://wa.me/5521999999999?text=Oi"),
            Some((
                TargetKind::WhatsApp,
                "https://web.whatsapp.com/send/?phone=5521999999999&text=Oi".to_string()
            ))
        );
    }

    #[test]
    fn resolves_telegram_slack_and_combox_wrapper() {
        assert_eq!(
            resolve_deep_link("https://t.me/comboxapp"),
            Some((
                TargetKind::Telegram,
                "https://web.telegram.org/k/#@comboxapp".to_string()
            ))
        );
        assert_eq!(
            resolve_deep_link("tg://resolve?domain=comboxapp"),
            Some((
                TargetKind::Telegram,
                "https://web.telegram.org/k/#@comboxapp".to_string()
            ))
        );
        assert_eq!(
            resolve_deep_link("slack://open"),
            Some((TargetKind::Slack, "https://app.slack.com/client".to_string()))
        );
        assert_eq!(
            resolve_deep_link("combox://open?url=https%3A%2F%2Fwa.me%2F5511999999999"),
            Some((
                TargetKind::WhatsApp,
                "https://web.whatsapp.com/send/?phone=5511999999999".to_string()
            ))
        );
    }

    #[test]
    fn ignores_unrelated_urls() {
        assert_eq!(resolve_deep_link("https://example.com/hello"), None);
        assert_eq!(resolve_deep_link("not a url"), None);
    }
}
