use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Direction {
    #[default]
    TB,
    TD,
    BT,
    LR,
    RL,
}

impl Direction {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_uppercase().as_str() {
            "TB" => Some(Self::TB),
            "TD" => Some(Self::TD),
            "BT" => Some(Self::BT),
            "LR" => Some(Self::LR),
            "RL" => Some(Self::RL),
            _ => None,
        }
    }

    pub fn normalized(self) -> Self {
        match self {
            Self::TD => Self::TB,
            other => other,
        }
    }

    pub fn is_horizontal(self) -> bool {
        matches!(self, Self::LR | Self::RL)
    }

    pub fn is_reversed(self) -> bool {
        matches!(self, Self::BT | Self::RL)
    }

    pub fn sign(self) -> f64 {
        if self.is_reversed() {
            -1.0
        } else {
            1.0
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::TB => "TB",
            Self::TD => "TD",
            Self::BT => "BT",
            Self::LR => "LR",
            Self::RL => "RL",
        }
    }

    pub fn opposite(self) -> Self {
        match self.normalized() {
            Self::TB => Self::BT,
            Self::BT => Self::TB,
            Self::LR => Self::RL,
            Self::RL => Self::LR,
            Self::TD => Self::TB,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum NodeShape {
    #[default]
    Rect,
    Round,
    Stadium,
    Subroutine,
    Cylinder,
    Circle,
    DoubleCircle,
    Asymmetric,
    Diamond,
    Hexagon,
    Parallelogram,
    ParallelogramAlt,
    Trapezoid,
    TrapezoidAlt,
}

impl NodeShape {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Rect => "rect",
            Self::Round => "round",
            Self::Stadium => "stadium",
            Self::Subroutine => "subroutine",
            Self::Cylinder => "cylinder",
            Self::Circle => "circle",
            Self::DoubleCircle => "double_circle",
            Self::Asymmetric => "asymmetric",
            Self::Diamond => "diamond",
            Self::Hexagon => "hexagon",
            Self::Parallelogram => "parallelogram",
            Self::ParallelogramAlt => "parallelogram_alt",
            Self::Trapezoid => "trapezoid",
            Self::TrapezoidAlt => "trapezoid_alt",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArrowHead {
    None,
    Arrow,
    Circle,
    Cross,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EdgeLine {
    Solid,
    Thick,
    Dotted,
    Invisible,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Node {
    pub id: String,
    pub label: String,
    pub shape: NodeShape,
    pub parent: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Subgraph {
    pub id: String,
    pub title: String,
    pub parent: Option<String>,
    pub direction: Option<Direction>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Edge {
    pub id: usize,
    pub from: String,
    pub to: String,
    pub line: EdgeLine,
    pub head_start: ArrowHead,
    pub head_end: ArrowHead,
    pub label: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct StyleProps {
    pub fill: Option<String>,
    pub stroke: Option<String>,
    pub stroke_width: Option<f64>,
    pub stroke_dasharray: Option<String>,
    pub color: Option<String>,
    pub extra: Vec<(String, String)>,
}

impl StyleProps {
    pub fn merge_from(&mut self, other: &StyleProps) {
        if other.fill.is_some() {
            self.fill = other.fill.clone();
        }
        if other.stroke.is_some() {
            self.stroke = other.stroke.clone();
        }
        if other.stroke_width.is_some() {
            self.stroke_width = other.stroke_width;
        }
        if other.stroke_dasharray.is_some() {
            self.stroke_dasharray = other.stroke_dasharray.clone();
        }
        if other.color.is_some() {
            self.color = other.color.clone();
        }
        for (k, v) in &other.extra {
            if let Some(existing) = self.extra.iter_mut().find(|(ek, _)| ek == k) {
                existing.1 = v.clone();
            } else {
                self.extra.push((k.clone(), v.clone()));
            }
        }
    }

    pub fn parse_css(input: &str) -> Self {
        let mut props = StyleProps::default();
        for part in split_top_level(input, ',') {
            let item = part.trim();
            if item.is_empty() {
                continue;
            }
            if let Some((k, v)) = item.split_once(':') {
                let key = k.trim().to_ascii_lowercase();
                let val = v.trim().to_string();
                match key.as_str() {
                    "fill" => props.fill = Some(val),
                    "stroke" => props.stroke = Some(val),
                    "stroke-width" => {
                        let cleaned = val.trim_end_matches("px").trim();
                        if let Ok(w) = cleaned.parse::<f64>() {
                            props.stroke_width = Some(w);
                        }
                    }
                    "stroke-dasharray" => props.stroke_dasharray = Some(val),
                    "color" => props.color = Some(val),
                    _ => props.extra.push((key, val)),
                }
            }
        }
        props
    }
}

fn split_top_level(input: &str, sep: char) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut depth = 0usize;
    for (idx, ch) in input.char_indices() {
        match ch {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth = depth.saturating_sub(1),
            c if c == sep && depth == 0 => {
                out.push(&input[start..idx]);
                start = idx + c.len_utf8();
            }
            _ => {}
        }
    }
    out.push(&input[start..]);
    out
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiagramConfig {
    pub node_spacing: f64,
    pub rank_spacing: f64,
    pub curve: String,
    pub font_size: f64,
    pub padding: f64,
    pub diagram_padding: f64,
    pub cluster_padding: f64,
    pub max_label_width: f64,
}

impl Default for DiagramConfig {
    fn default() -> Self {
        Self {
            node_spacing: 50.0,
            rank_spacing: 55.0,
            curve: "rounded".to_string(),
            font_size: 16.0,
            padding: 12.0,
            diagram_padding: 16.0,
            cluster_padding: 20.0,
            max_label_width: 240.0,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Diagram {
    pub direction: Direction,
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    pub subgraphs: Vec<Subgraph>,
    pub class_defs: BTreeMap<String, StyleProps>,
    pub node_styles: BTreeMap<String, StyleProps>,
    pub node_classes: BTreeMap<String, Vec<String>>,
    pub edge_styles: BTreeMap<usize, StyleProps>,
    pub config: DiagramConfig,
    pub warnings: Vec<String>,
}

impl Diagram {
    pub fn effective_direction(&self, subgraph_id: Option<&str>) -> Direction {
        let mut current = subgraph_id;
        while let Some(id) = current {
            if let Some(sg) = self.subgraphs.iter().find(|s| s.id == id) {
                if let Some(dir) = sg.direction {
                    return dir.normalized();
                }
                current = sg.parent.as_deref();
            } else {
                break;
            }
        }
        self.direction.normalized()
    }

    pub fn node_style(&self, id: &str) -> StyleProps {
        let mut out = StyleProps::default();
        if let Some(classes) = self.node_classes.get(id) {
            for cls in classes {
                if let Some(def) = self.class_defs.get(cls) {
                    out.merge_from(def);
                }
            }
        }
        if let Some(inline) = self.node_styles.get(id) {
            out.merge_from(inline);
        }
        out
    }

    pub fn subgraph_style(&self, id: &str) -> StyleProps {
        let key = format!("subgraph:{id}");
        let mut out = StyleProps::default();
        if let Some(classes) = self.node_classes.get(&key) {
            for cls in classes {
                if let Some(def) = self.class_defs.get(cls) {
                    out.merge_from(def);
                }
            }
        }
        if let Some(inline) = self.node_styles.get(&key) {
            out.merge_from(inline);
        }
        out
    }

    pub fn is_subgraph(&self, id: &str) -> bool {
        self.subgraphs.iter().any(|s| s.id == id)
    }
}
