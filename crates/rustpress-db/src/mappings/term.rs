use rustpress_core::{Term, TermAssignment, TermId, TermTaxonomy, TermTaxonomyId};
use sqlx::FromRow;

#[derive(Debug, Clone, FromRow)]
pub struct TermRow {
    pub term_id: i64,
    pub name: String,
    pub slug: String,
    pub term_group: i64,
    pub term_taxonomy_id: i64,
    pub taxonomy: String,
    pub description: String,
    pub parent: i64,
    pub count: i64,
}

pub fn term_row_to_assignment(row: TermRow) -> TermAssignment {
    TermAssignment {
        term: Term {
            term_id: TermId::new(row.term_id),
            name: row.name,
            slug: row.slug,
            term_group: row.term_group,
        },
        taxonomy: TermTaxonomy {
            term_taxonomy_id: TermTaxonomyId::new(row.term_taxonomy_id),
            term_id: TermId::new(row.term_id),
            taxonomy: row.taxonomy,
            description: row.description,
            parent: TermId::new(row.parent),
            count: row.count,
        },
    }
}
