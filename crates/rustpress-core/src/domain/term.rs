use serde::{Deserialize, Serialize};

use super::ids::{TermId, TermTaxonomyId};

/// Maps to `wp_terms`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Term {
    pub term_id: TermId,
    pub name: String,
    pub slug: String,
    pub term_group: i64,
}

/// Maps to `wp_term_taxonomy`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TermTaxonomy {
    pub term_taxonomy_id: TermTaxonomyId,
    pub term_id: TermId,
    pub taxonomy: String,
    pub description: String,
    pub parent: TermId,
    pub count: i64,
}

/// Convenience aggregate used by read models.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TermAssignment {
    pub term: Term,
    pub taxonomy: TermTaxonomy,
}
