use rss::Channel;
use std::fmt::Write;
use thiserror::Error;

/// Errors that can occur when working with RSS feed data.
#[derive(Debug, Error)]
pub enum FeedError {
    /// Parsing the RSS data failed.
    #[error("failed to parse RSS channel: {0}")]
    Parse(#[from] rss::Error),
}

/// Parse an RSS channel from a UTF-8 XML document.
///
/// # Errors
/// Returns [`FeedError::Parse`] when the input cannot be parsed as an RSS channel.
pub fn parse_channel(xml: &str) -> Result<Channel, FeedError> {
    Channel::read_from(xml.as_bytes()).map_err(FeedError::from)
}

/// Build a human readable summary for an RSS channel.
///
/// The summary highlights basic channel metadata and lists the most recent
/// items up to the provided limit. A `None` limit prints all items.
pub fn format_summary(channel: &Channel, limit: Option<usize>) -> String {
    let mut buffer = String::new();
    let title = channel.title();
    let description = channel.description();
    let link = channel.link();
    let total_items = channel.items().len();

    writeln!(&mut buffer, "Feed: {title}").ok();
    if !description.trim().is_empty() {
        writeln!(
            &mut buffer,
            "Description: {}",
            collapse_whitespace(description)
        )
        .ok();
    }
    if !link.trim().is_empty() {
        writeln!(&mut buffer, "Home: {link}").ok();
    }
    if let Some(last_build) = channel.last_build_date() {
        if !last_build.trim().is_empty() {
            writeln!(&mut buffer, "Last build: {last_build}").ok();
        }
    }
    writeln!(&mut buffer, "Items available: {total_items}").ok();
    buffer.push('\n');

    let item_limit = limit.unwrap_or(usize::MAX);

    for (idx, item) in channel.items().iter().take(item_limit).enumerate() {
        let title = item.title().unwrap_or("Untitled");
        let link = item.link().unwrap_or("(no link provided)");
        let title = collapse_whitespace(title);
        let link = collapse_whitespace(link);
        writeln!(&mut buffer, "{:>2}. {title}", idx + 1).ok();
        writeln!(&mut buffer, "    Link: {link}").ok();
        if let Some(pub_date) = item.pub_date() {
            if !pub_date.trim().is_empty() {
                writeln!(&mut buffer, "    Published: {pub_date}").ok();
            }
        }
        if let Some(description) = item.description() {
            let description = collapse_whitespace(description);
            if !description.is_empty() {
                let snippet = truncate_with_ellipsis(&description, 160);
                writeln!(&mut buffer, "    Summary: {snippet}").ok();
            }
        }
        buffer.push('\n');
    }

    buffer.trim_end().to_string()
}

fn collapse_whitespace(input: &str) -> String {
    input.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn truncate_with_ellipsis(input: &str, max_chars: usize) -> String {
    if input.chars().count() <= max_chars {
        return input.to_string();
    }

    let truncated: String = input.chars().take(max_chars.saturating_sub(1)).collect();
    format!("{truncated}…")
}

#[cfg(test)]
mod tests {
    use super::{collapse_whitespace, format_summary, parse_channel, truncate_with_ellipsis};

    const SAMPLE_FEED: &str = include_str!("../tests/fixtures/sample_feed.xml");

    #[test]
    fn collapse_whitespace_squashes_runs() {
        assert_eq!(collapse_whitespace("Hello\n\tworld"), "Hello world");
    }

    #[test]
    fn truncate_with_ellipsis_adds_suffix() {
        assert_eq!(truncate_with_ellipsis("abc", 5), "abc");
        assert_eq!(truncate_with_ellipsis("abcdef", 3), "ab…");
    }

    #[test]
    fn summary_includes_feed_metadata_and_first_item() {
        let channel = parse_channel(SAMPLE_FEED).expect("feed parses");
        let summary = format_summary(&channel, Some(1));

        assert!(summary.contains("Business Logistics & SCM"));
        assert!(summary.contains("Change and Dynamics of a Business Environment"));
    }
}
