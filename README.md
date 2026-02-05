# RSS Feed Summarizer

This utility reads an RSS XML document and prints a concise, human-friendly
summary of the channel metadata and the most recent items. It is useful for
digesting feeds that do not provide readable styling, such as the example feed
from the Business Logistics &amp; SCM blog.

## Usage

```bash
# Summarise a feed stored in a file
cargo run -- path/to/feed.xml

# Limit the output to the first three items
cargo run -- path/to/feed.xml --limit 3

# Read feed data from standard input
curl https://example.com/feed.xml | cargo run --
```

The binary accepts UTF-8 encoded RSS 2.0 XML.

## Running tests

```bash
cargo test
```
