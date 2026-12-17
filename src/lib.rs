//! [`tide`] endpoint for [`static-files`](https://docs.rs/static-files/0.3.3/static_files/) embedded resources.
//!
//! # Compatibility
//!
//! Incompatible `static-files` releases are supported through additive Cargo
//! features (`static-files-02`, `static-files-03`, ...). The crate version
//! tracks the supported [`tide`] major/minor line.

mod compat;

use std::sync::Arc;

use async_trait::async_trait;
use tide::{
    http::{headers, Method, StatusCode},
    Body, Request, Response, Result,
};

pub use compat::{
    decide_response, if_match_matches, if_none_match_matches, normalize_path, resolve_resource,
    DefaultResourceFiles, PathError, ResourceFile, ResourceFilesCollection, ResponseDecision,
    INDEX_HTML, METHOD_NOT_ALLOWED_BODY, NOT_FOUND_BODY,
};

/// [`tide`] endpoint serving embedded static resources.
pub struct ResourceFiles<C = DefaultResourceFiles> {
    path: String,
    files: Arc<C>,
    resolve_defaults: bool,
    not_found_resolves_to: Option<String>,
}

impl<C> Clone for ResourceFiles<C> {
    fn clone(&self) -> Self {
        Self {
            path: self.path.clone(),
            files: Arc::clone(&self.files),
            resolve_defaults: self.resolve_defaults,
            not_found_resolves_to: self.not_found_resolves_to.clone(),
        }
    }
}

impl<C> ResourceFiles<C> {
    /// Creates an endpoint mounted at `path` (for example `/` or `/static`).
    #[must_use]
    pub fn new(path: &str, files: C) -> Self {
        Self {
            path: path.trim_end_matches('/').to_string(),
            files: Arc::new(files),
            resolve_defaults: true,
            not_found_resolves_to: None,
        }
    }

    /// Disables resolving `.../` to `.../index.html`.
    #[must_use]
    pub fn do_not_resolve_defaults(mut self) -> Self {
        self.resolve_defaults = false;
        self
    }

    /// Resolves missing resources to `path`.
    #[must_use]
    pub fn resolve_not_found_to<S: Into<String>>(mut self, path: S) -> Self {
        self.not_found_resolves_to = Some(path.into());
        self
    }

    /// Resolves missing resources to `index.html`.
    #[must_use]
    pub fn resolve_not_found_to_root(self) -> Self {
        self.resolve_not_found_to(INDEX_HTML)
    }
}

impl<C> ResourceFiles<C>
where
    C: ResourceFilesCollection,
{
    fn relative_path<'a>(&self, request_path: &'a str) -> Option<&'a str> {
        if self.path.is_empty() {
            return Some(request_path);
        }
        if request_path == self.path {
            return Some("/");
        }
        let rest = request_path.strip_prefix(&self.path)?;
        rest.starts_with('/').then_some(rest)
    }

    fn handle(
        &self,
        method: &Method,
        request_path: &str,
        if_match: Option<&str>,
        if_none_match: Option<&str>,
    ) -> Response
    where
        C: ResourceFilesCollection,
    {
        let head = *method == Method::Head;
        if *method != Method::Get && !head {
            let body = if head {
                Vec::new()
            } else {
                METHOD_NOT_ALLOWED_BODY.to_vec()
            };
            return build_response(
                405,
                body,
                Some("text/plain"),
                None,
                Some(("allow", "GET, HEAD")),
            );
        }

        let Some(request_path) = self.relative_path(request_path) else {
            return not_found(head);
        };

        match resolve_resource(
            self.files.as_ref(),
            request_path,
            self.resolve_defaults,
            self.not_found_resolves_to.as_deref(),
        ) {
            Ok(Some(resource)) => {
                let decision = decide_response(resource, if_match, if_none_match);
                let body = if head {
                    Vec::new()
                } else {
                    decision.body.to_vec()
                };
                build_response(
                    decision.status,
                    body,
                    Some(decision.content_type),
                    Some(decision.etag.as_str()),
                    None,
                )
            }
            Ok(None) => not_found(head),
            Err(_) => build_response(
                400,
                if head {
                    Vec::new()
                } else {
                    b"Bad request".to_vec()
                },
                Some("text/plain"),
                None,
                None,
            ),
        }
    }
}

fn not_found(head: bool) -> Response {
    build_response(
        404,
        if head {
            Vec::new()
        } else {
            NOT_FOUND_BODY.to_vec()
        },
        Some("text/plain"),
        None,
        None,
    )
}

fn build_response(
    status: u16,
    body: Vec<u8>,
    content_type: Option<&str>,
    etag: Option<&str>,
    extra_header: Option<(&str, &str)>,
) -> Response {
    let mut builder =
        Response::builder(StatusCode::try_from(status).unwrap_or(StatusCode::InternalServerError));
    if let Some(content_type) = content_type {
        builder = builder.header(headers::CONTENT_TYPE, content_type);
    }
    if let Some(etag) = etag {
        builder = builder.header(headers::ETAG, etag);
    }
    if let Some((name, value)) = extra_header {
        builder = builder.header(name, value);
    }
    builder.body(Body::from_bytes(body)).build()
}

#[async_trait]
impl<State, C> tide::Endpoint<State> for ResourceFiles<C>
where
    State: Clone + Send + Sync + 'static,
    C: ResourceFilesCollection + Send + Sync + 'static,
{
    async fn call(&self, req: Request<State>) -> Result {
        let method = req.method();
        let path = req.url().path().to_string();
        let if_match = req
            .header(headers::IF_MATCH)
            .and_then(|values| values.iter().next())
            .map(|value| value.as_str());
        let if_none_match = req
            .header(headers::IF_NONE_MATCH)
            .and_then(|values| values.iter().next())
            .map(|value| value.as_str());
        Ok(self.handle(&method, &path, if_match, if_none_match))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(all(feature = "static-files-02", not(feature = "static-files-03")))]
    use static_files_02::Resource;
    #[cfg(feature = "static-files-03")]
    use static_files_03::Resource;

    fn files() -> DefaultResourceFiles {
        let mut files = DefaultResourceFiles::new();
        files.insert(
            "index.html",
            Resource {
                data: b"<h1>Hello</h1>",
                modified: 7,
                mime_type: "text/html",
            },
        );
        files
    }

    #[async_std::test]
    async fn serves_root_and_rejects_methods() {
        let mut app = tide::new();
        app.at("/").get(ResourceFiles::new("/", files()));

        let request = tide::http::Request::new(Method::Get, "http://example.com/");
        let response: Response = app.respond(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::Ok);
        assert_eq!(
            response.header(headers::CONTENT_TYPE).unwrap().as_str(),
            "text/html"
        );
        assert_eq!(response.header(headers::ETAG).unwrap().as_str(), "\"e:7\"");

        let post_request = tide::http::Request::new(Method::Post, "http://example.com/");
        let post: Response = app.respond(post_request).await.unwrap();
        assert_eq!(post.status(), StatusCode::MethodNotAllowed);
    }
}
