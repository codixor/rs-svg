use crate::SvgAttr;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SvgAnimationKind {
    Attribute,
    Transform,
}

#[derive(Clone, Debug, PartialEq)]
pub enum SvgAnimationRepeat {
    Count(f32),
    Indefinite,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgAnimation {
    pub kind: SvgAnimationKind,
    pub attribute_name: String,
    pub transform_type: Option<String>,
    pub from: Option<String>,
    pub to: Option<String>,
    pub by: Option<String>,
    pub values: Vec<String>,
    pub key_times: Vec<f32>,
    pub key_splines: Vec<String>,
    pub dur: String,
    pub begin: Option<String>,
    pub repeat: Option<SvgAnimationRepeat>,
    pub fill: Option<String>,
    pub calc_mode: Option<String>,
    pub additive: Option<String>,
    pub attrs: Vec<SvgAttr>,
}

impl SvgAnimation {
    #[must_use]
    pub fn new(attribute_name: impl Into<String>, dur: impl Into<String>) -> Self {
        Self {
            kind: SvgAnimationKind::Attribute,
            attribute_name: attribute_name.into(),
            transform_type: None,
            from: None,
            to: None,
            by: None,
            values: Vec::new(),
            key_times: Vec::new(),
            key_splines: Vec::new(),
            dur: dur.into(),
            begin: None,
            repeat: None,
            fill: None,
            calc_mode: None,
            additive: None,
            attrs: Vec::new(),
        }
    }

    #[must_use]
    pub fn transform(transform_type: impl Into<String>, dur: impl Into<String>) -> Self {
        Self {
            kind: SvgAnimationKind::Transform,
            attribute_name: "transform".to_string(),
            transform_type: Some(transform_type.into()),
            from: None,
            to: None,
            by: None,
            values: Vec::new(),
            key_times: Vec::new(),
            key_splines: Vec::new(),
            dur: dur.into(),
            begin: None,
            repeat: None,
            fill: None,
            calc_mode: None,
            additive: None,
            attrs: Vec::new(),
        }
    }

    #[must_use]
    pub fn with_from(mut self, value: impl Into<String>) -> Self {
        self.from = Some(value.into());
        self
    }

    #[must_use]
    pub fn with_to(mut self, value: impl Into<String>) -> Self {
        self.to = Some(value.into());
        self
    }

    #[must_use]
    pub fn with_by(mut self, value: impl Into<String>) -> Self {
        self.by = Some(value.into());
        self
    }

    #[must_use]
    pub fn with_values<I, S>(mut self, values: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.values = values.into_iter().map(Into::into).collect();
        self
    }

    #[must_use]
    pub fn with_key_times(mut self, values: Vec<f32>) -> Self {
        self.key_times = values;
        self
    }

    #[must_use]
    pub fn with_key_splines<I, S>(mut self, values: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.key_splines = values.into_iter().map(Into::into).collect();
        self
    }

    #[must_use]
    pub fn with_begin(mut self, value: impl Into<String>) -> Self {
        self.begin = Some(value.into());
        self
    }

    #[must_use]
    pub fn with_repeat(mut self, repeat: SvgAnimationRepeat) -> Self {
        self.repeat = Some(repeat);
        self
    }

    #[must_use]
    pub fn with_fill(mut self, value: impl Into<String>) -> Self {
        self.fill = Some(value.into());
        self
    }

    #[must_use]
    pub fn with_calc_mode(mut self, value: impl Into<String>) -> Self {
        self.calc_mode = Some(value.into());
        self
    }

    #[must_use]
    pub fn with_additive(mut self, value: impl Into<String>) -> Self {
        self.additive = Some(value.into());
        self
    }

    #[must_use]
    pub fn with_attr(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.attrs.push(SvgAttr::new(name, value));
        self
    }
}
