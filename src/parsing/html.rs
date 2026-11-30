// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Arin Balyan
// Last modified: 2026-11-30

//! CSS-selector HTML parsers.
//!
//! See documentation/006-architecture.md.

// Rust guideline compliant 2026-10-09

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use scraper::{Html, Selector};

use super::html_fragment;
use super::{Parser, Record};
use crate::fetching::Response;

/// Parser for HTML pages driven by declarative selectors.
#[derive(Debug, Clone, Default)]
pub struct HtmlParser {
    item_selector: String,
    title_selector: String,
    company_selector: String,
    url_selector: String,
    url_attribute: String,
    attributes: BTreeMap<String, Vec<String>>,
    markup: BTreeSet<String>,
}

impl HtmlParser {
    /// Build a parser from CSS selectors.
    ///
    /// # Errors
    /// Returns a diagnostic when a selector is invalid.
    pub fn new(
        item_selector: impl Into<String>,
        title_selector: impl Into<String>,
        company_selector: impl Into<String>,
        url_selector: impl Into<String>,
        url_attribute: impl Into<String>,
    ) -> Result<Self, String> {
        let item_selector = item_selector.into();
        let title_selector = title_selector.into();
        let company_selector = company_selector.into();
        let url_selector = url_selector.into();
        let url_attribute = url_attribute.into();
        for selector in [
            &item_selector,
            &title_selector,
            &company_selector,
            &url_selector,
        ] {
            Selector::parse(selector)
                .map_err(|error| format!("invalid CSS selector {selector}: {error}"))?;
        }
        Ok(Self {
            item_selector,
            title_selector,
            company_selector,
            url_selector,
            url_attribute,
            attributes: BTreeMap::new(),
            markup: BTreeSet::new(),
        })
    }

    /// Add ordered attribute fallbacks and markup conversion per field.
    #[must_use]
    pub fn with_fields(
        mut self,
        attributes: BTreeMap<String, Vec<String>>,
        markup: std::collections::BTreeSet<String>,
    ) -> Self {
        self.attributes = attributes;
        self.markup = markup;
        self
    }
}

impl Parser for HtmlParser {
    fn parse(&self, response: &Response) -> Result<Vec<Record>, String> {
        let document = Html::parse_document(response.text()?);
        let items = Selector::parse(&self.item_selector)
            .map_err(|error| format!("invalid item selector: {error}"))?;
        let titles = Selector::parse(&self.title_selector)
            .map_err(|error| format!("invalid title selector: {error}"))?;
        let companies = Selector::parse(&self.company_selector)
            .map_err(|error| format!("invalid company selector: {error}"))?;
        let urls = Selector::parse(&self.url_selector)
            .map_err(|error| format!("invalid URL selector: {error}"))?;
        let mut records = Vec::new();
        for item in document.select(&items) {
            let field = |name: &str, selector: Option<&Selector>| -> String {
                let value = selector
                    .and_then(|selector| selected(item, selector))
                    .map_or_else(String::new, |node| node.text().collect::<String>());
                let value = value.trim();
                let value = if value.is_empty() {
                    self.attributes
                        .get(name)
                        .and_then(|names| attribute_of_any(item, names))
                        .unwrap_or_default()
                } else {
                    value.to_owned()
                };
                if self.markup.contains(name) {
                    html_fragment::to_text(&value)
                } else {
                    value
                }
            };
            let title = field("title", Some(&titles));
            let company = field("company", Some(&companies));
            let url = attribute_of(item, &urls, &self.url_attribute);
            let Ok(mut record) = Record::new(url.clone(), title, company) else {
                continue;
            };
            let location = field("location", None);
            let description = field("description", None);
            let date_posted = field("date_posted", None);
            let direct = field("job_url_direct", None);
            if !location.is_empty() {
                record.location = Some(location);
            }
            if !description.is_empty() {
                record.description = Some(description);
            }
            if !date_posted.is_empty() {
                record.date_posted = Some(date_posted);
            }
            if !direct.is_empty() {
                record.job_url_direct = Some(direct);
            }
            record.apply_route = Some(super::classify_apply_route(None, Some(&url)));
            records.push(record);
        }
        if records.is_empty() {
            return Err("no records matched the configured selectors".to_owned());
        }
        Ok(records)
    }
}

fn attribute_of_any(root: scraper::ElementRef<'_>, names: &[String]) -> Option<String> {
    names.iter().find_map(|name| {
        root.value()
            .attr(name)
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
    })
}

fn attribute_of(root: scraper::ElementRef<'_>, selector: &Selector, name: &str) -> String {
    selected(root, selector)
        .and_then(|node| node.value().attr(name))
        .unwrap_or_default()
        .trim()
        .to_owned()
}

/// Prefer the item itself when the field selector matches it, then descendants.
fn selected<'a>(
    root: scraper::ElementRef<'a>,
    selector: &Selector,
) -> Option<scraper::ElementRef<'a>> {
    if selector.matches(&root) {
        Some(root)
    } else {
        root.select(selector).next()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_jobs_with_selectors() {
        let body = "<div class='job'><a href='/jobs/1'>Engineer</a><span>Acme</span></div>";
        let response = Response::new(
            "https://example.test/jobs",
            200,
            BTreeMap::new(),
            body.as_bytes().to_vec(),
        )
        .expect("bounded response");
        let parser = HtmlParser::new(".job", "a", "span", "a", "href").expect("valid selectors");
        let records = parser.parse(&response).expect("records parsed");
        assert_eq!(records[0].title, "Engineer");
        assert_eq!(records[0].company, "Acme");
    }

    #[test]
    fn parses_item_that_is_also_the_link() {
        let body = "<a class='job' href='/jobs/1'><span>Engineer</span><b>Acme</b></a>";
        let response = Response::new(
            "https://example.test/jobs",
            200,
            BTreeMap::new(),
            body.as_bytes().to_vec(),
        )
        .expect("bounded response");
        let parser =
            HtmlParser::new(".job", "span", "b", "a.job", "href").expect("valid selectors");
        let records = parser.parse(&response).expect("records parsed");
        assert_eq!(records[0].url, "/jobs/1");
    }

    #[test]
    fn rejects_invalid_selector() {
        assert!(
            HtmlParser::new("[", "a", "span", "a", "href")
                .unwrap_err()
                .contains("invalid CSS selector")
        );
    }

    #[test]
    fn title_comes_from_configured_attribute() {
        let body = "<div class='job' data-title='Engineer' href='/jobs/1'><b>Acme</b></div>";
        let response = Response::new(
            "https://example.test/jobs",
            200,
            BTreeMap::new(),
            body.as_bytes().to_vec(),
        )
        .expect("bounded response");
        let parser = HtmlParser::new(".job", "h3", "b", ".job", "href")
            .expect("valid selectors")
            .with_fields(
                BTreeMap::from([(
                    "title".to_owned(),
                    vec!["data-title".to_owned(), "aria-label".to_owned()],
                )]),
                BTreeSet::new(),
            );
        let records = parser.parse(&response).expect("records parsed");
        assert_eq!(records[0].title, "Engineer");
    }

    #[test]
    fn uses_second_attribute_when_first_is_absent() {
        let body = "<div class='job' aria-label='Data' href='/jobs/2'><b>Labs</b></div>";
        let response = Response::new(
            "https://example.test/jobs",
            200,
            BTreeMap::new(),
            body.as_bytes().to_vec(),
        )
        .expect("bounded response");
        let parser = HtmlParser::new(".job", "h3", "b", ".job", "href")
            .expect("valid selectors")
            .with_fields(
                BTreeMap::from([(
                    "title".to_owned(),
                    vec!["data-title".to_owned(), "aria-label".to_owned()],
                )]),
                BTreeSet::new(),
            );
        let records = parser.parse(&response).expect("records parsed");
        assert_eq!(records[0].title, "Data");
    }

    #[test]
    fn converts_marked_description_and_keeps_plain_fields() {
        let body = "<div class='job' href='/jobs/3' data-description='<p>Build &amp; ship</p>' data-title='Engineer'><b>Acme</b></div>";
        let response = Response::new(
            "https://example.test/jobs",
            200,
            BTreeMap::new(),
            body.as_bytes().to_vec(),
        )
        .expect("bounded response");
        let parser = HtmlParser::new(".job", "h3", "b", ".job", "href")
            .expect("valid selectors")
            .with_fields(
                BTreeMap::from([
                    ("title".to_owned(), vec!["data-title".to_owned()]),
                    (
                        "description".to_owned(),
                        vec!["data-description".to_owned()],
                    ),
                ]),
                BTreeSet::from(["description".to_owned()]),
            );
        let records = parser.parse(&response).expect("records parsed");
        assert_eq!(records[0].title, "Engineer");
        assert_eq!(records[0].description.as_deref(), Some("Build & ship"));
    }
}
