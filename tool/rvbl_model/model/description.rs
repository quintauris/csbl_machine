// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum DescriptionContentType {
    #[serde(rename = "text/plain")]
    TextPlain,
    #[serde(rename = "text/markdown")]
    TextMarkdown,
    #[serde(rename = "text/html")]
    TextHtml,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Description {
    pub content_type: Option<DescriptionContentType>,
    pub content: String,
}

impl Description {
    #[allow(unused)]
    pub fn resolve_content_type(&self) -> DescriptionContentType {
        match &self.content_type {
            Some(c) => c.clone(),
            None => DescriptionContentType::TextPlain,
        }
    }
}

#[allow(unused)]
pub trait Described {
    fn resolve_description(&self) -> Option<String>;
}

#[cfg(test)]
mod tests {
    use super::*;

    static DESCRIPTION: Description = Description {
        content_type: None,
        content: String::new(),
    };

    #[test]
    fn test_description_resolve_content_type() {
        let mut description = DESCRIPTION.clone();

        assert!(matches!(
            description.resolve_content_type(),
            DescriptionContentType::TextPlain
        ));

        description.content_type = Some(DescriptionContentType::TextMarkdown);
        assert!(matches!(
            description.resolve_content_type(),
            DescriptionContentType::TextMarkdown
        ));
    }
}
