use crate::{Error, Identity};
use keel_document::{Collection, Shape};
use radicula_document::{Document, Value};
use serde::Serialize;
use std::collections::BTreeSet;
use std::sync::Arc;

pub struct Evaluation<'a> {
    pub identity: &'a Identity,
    pub app: Option<&'a str>,
    pub values: &'a Value,
}

#[derive(Clone)]
pub struct Definition {
    pub name: String,
    pub shape: Shape,
    pub default: Value,
    pub options: Vec<Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Slot {
    pub kind: String,
    pub name: Option<String>,
    pub builtin: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Summary {
    pub name: String,
    pub default: Value,
    pub options: Vec<Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Scopes {
    pub scopes: Vec<Slot>,
    pub definitions: Vec<Summary>,
}

#[derive(Default)]
pub struct Decision {
    pub options: Option<Vec<Value>>,
    pub force: Option<Value>,
    pub readonly: bool,
}

type Policy = Arc<dyn Fn(&Evaluation<'_>, &Definition) -> Decision + Send + Sync>;

pub struct Catalog {
    pub(crate) definitions: Vec<Definition>,
    apps: Vec<String>,
    builtin: BTreeSet<String>,
    policy: Policy,
    pub(crate) presentation: bool,
}

impl Definition {
    pub fn validate(&self, value: &Value) -> Result<(), Error> {
        let held = Document::new(value.clone())?;
        Collection::new(&self.name, self.shape.clone())?
            .validate(&held)
            .map_err(|_| Error::Invalid(self.name.clone()))?;
        if !self.options.is_empty() && !self.options.contains(value) {
            return Err(Error::Invalid(self.name.clone()));
        }
        Ok(())
    }
}

impl Catalog {
    pub fn new(definitions: Vec<Definition>, apps: Vec<String>) -> Result<Self, Error> {
        let mut names = BTreeSet::new();
        for definition in &definitions {
            if !name(&definition.name) || !names.insert(definition.name.clone()) {
                return Err(Error::Invalid("definition names".into()));
            }
            definition.validate(&definition.default)?;
            for option in &definition.options {
                definition.validate(option)?;
            }
        }
        names.clear();
        if apps
            .iter()
            .any(|app| !slug(app) || !names.insert(app.clone()))
        {
            return Err(Error::Invalid("application names".into()));
        }
        Ok(Self {
            definitions,
            builtin: apps.iter().cloned().collect(),
            apps,
            policy: Arc::new(|_, _| Decision::default()),
            presentation: false,
        })
    }

    pub fn extend(mut self, apps: Vec<String>) -> Result<Self, Error> {
        let mut seen = BTreeSet::new();
        for app in apps {
            if !slug(&app) || !seen.insert(app.clone()) {
                return Err(Error::Invalid("application names".into()));
            }
            if !self.apps.contains(&app) {
                self.apps.push(app);
            }
        }
        Ok(self)
    }

    pub fn apps(&self) -> &[String] {
        &self.apps
    }

    pub fn scopes(&self) -> Scopes {
        let mut scopes = Vec::with_capacity(self.apps.len() + 1);
        scopes.push(Slot {
            kind: "shared".into(),
            name: None,
            builtin: true,
        });
        for app in &self.apps {
            scopes.push(Slot {
                kind: "app".into(),
                name: Some(app.clone()),
                builtin: self.builtin.contains(app),
            });
        }
        let definitions = self
            .definitions
            .iter()
            .map(|item| Summary {
                name: item.name.clone(),
                default: item.default.clone(),
                options: item.options.clone(),
            })
            .collect();
        Scopes {
            scopes,
            definitions,
        }
    }

    pub fn policy(
        mut self,
        policy: impl Fn(&Evaluation<'_>, &Definition) -> Decision + Send + Sync + 'static,
    ) -> Self {
        self.policy = Arc::new(policy);
        self
    }

    pub fn definition(&self, name: &str) -> Result<&Definition, Error> {
        self.definitions
            .iter()
            .find(|definition| definition.name == name)
            .ok_or(Error::Missing)
    }

    pub(crate) fn app(&self, app: Option<&str>) -> Result<(), Error> {
        if app.is_some_and(|app| !self.apps.iter().any(|known| known == app)) {
            return Err(Error::Denied);
        }
        Ok(())
    }

    pub(crate) fn decide(
        &self,
        context: &Evaluation<'_>,
        definition: &Definition,
    ) -> Result<Decision, Error> {
        self.app(context.app)?;
        let decision = (self.policy)(context, definition);
        if let Some(value) = &decision.force {
            definition.validate(value)?;
        }
        if let Some(options) = &decision.options {
            if options.is_empty() {
                return Err(Error::Corrupt);
            }
            for value in options {
                definition.validate(value)?;
            }
        }
        Ok(decision)
    }

    pub fn themes() -> Self {
        let definitions = [
            (
                "theme.family",
                "google",
                vec!["google", "google-accounts", "google-workspace", "material"],
            ),
            ("theme.tone", "system", vec!["system", "light", "dark"]),
        ]
        .into_iter()
        .map(|(name, default, options)| Definition {
            name: name.into(),
            shape: Shape::Text,
            default: default.into(),
            options: options.into_iter().map(Value::from).collect(),
        })
        .collect();
        let mut catalog = Self::new(definitions, vec!["ensign".into(), "folio".into()])
            .expect("static theme declarations");
        catalog.presentation = true;
        catalog
    }
}

pub(crate) fn slug(value: &str) -> bool {
    if value.is_empty() || value.len() > 64 {
        return false;
    }
    if value.starts_with('-') || value.ends_with('-') {
        return false;
    }
    value
        .bytes()
        .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

fn name(value: &str) -> bool {
    value.split('.').all(slug)
}
