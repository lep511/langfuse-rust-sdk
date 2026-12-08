//! The organization-level model definitions of `langfuse api organizations`
//! (organization-scoped key), and the `organization-models` alias resource.

use clap::{Args, ValueEnum};
use langfuse_rust_sdk::api::organization_models::ListOrganizationModelsParams;
use langfuse_rust_sdk::models::organization_models::OrganizationModelScopeFilter;

use crate::args::{AllPages, PageArgs};
use crate::error::Result;
use crate::operation::{Context, HttpMethod, Operation, OperationMeta, PreparedRequest};

/// `--scope` of `list-models`: the wire values of [`OrganizationModelScopeFilter`].
#[derive(Debug, Clone, Copy, ValueEnum)]
enum Scope {
    #[value(name = "ORGANIZATION")]
    Organization,
    #[value(name = "LANGFUSE")]
    Langfuse,
    #[value(name = "ALL")]
    All,
}

impl From<Scope> for OrganizationModelScopeFilter {
    fn from(scope: Scope) -> Self {
        match scope {
            Scope::Organization => OrganizationModelScopeFilter::Organization,
            Scope::Langfuse => OrganizationModelScopeFilter::Langfuse,
            Scope::All => OrganizationModelScopeFilter::All,
        }
    }
}

#[derive(Debug, Args)]
pub struct List {
    /// Whose definitions: ORGANIZATION (the organization's own), LANGFUSE (maintained by
    /// Langfuse, read-only) or ALL [server default: ORGANIZATION]
    #[arg(long, value_enum, help_heading = "Query")]
    scope: Option<Scope>,
    /// Only the models whose modelName contains this text (case-insensitive)
    #[arg(long, help_heading = "Query")]
    search: Option<String>,
    #[command(flatten)]
    page: PageArgs,
    #[command(flatten)]
    all: AllPages,
}

impl Operation for List {
    const META: OperationMeta = OperationMeta::new(
        "organizations",
        "list-models",
        "organizationModels_list",
        HttpMethod::Get,
        "/api/public/organizations/models",
    )
    .page()
    .columns(&["id", "scope", "modelName", "matchPattern", "updatedAt"]);

    fn prepare(&self, _ctx: &mut Context<'_>) -> Result<PreparedRequest> {
        PreparedRequest::new(&Self::META).query(&ListOrganizationModelsParams {
            page: self.page.page,
            limit: self.page.limit,
            scope: self.scope.map(Into::into),
            search: self.search.clone(),
        })
    }

    fn all_pages(&self) -> Option<&AllPages> {
        Some(&self.all)
    }
}

json_op! {
    Upsert {}
    meta = OperationMeta::new(
        "organizations", "upsert", "organizationModels_upsert",
        HttpMethod::Put, "/api/public/organizations/models",
    );
}

path_op! {
    Get {
        /// The model ID
        id => "id",
    }
    meta = OperationMeta::new(
        "organizations", "get-model", "organizationModels_get",
        HttpMethod::Get, "/api/public/organizations/models/{id}",
    );
}

path_op! {
    Delete {
        /// The model ID
        id => "id",
    }
    meta = OperationMeta::new(
        "organizations", "delete-model", "organizationModels_delete",
        HttpMethod::Delete, "/api/public/organizations/models/{id}",
    );
}

/// Help after `organizations upsert`.
pub const UPSERT_AFTER_HELP: &str = "Body fields (all required): modelName (the model is \
    created, or fully replaced, by this name), matchPattern (regular expression), pricingTiers \
    (exactly one with isDefault: true; prices in USD per unit).\n\nExample:\n  langfuse api \
    organizations upsert --body-json '{\"modelName\":\"my-llm\",\"matchPattern\":\"(?i)^my-llm$\",\
    \"pricingTiers\":[{\"name\":\"Standard\",\"isDefault\":true,\"priority\":0,\"conditions\":[],\
    \"prices\":{\"input\":0.000001,\"output\":0.000002}}]}'";

resource! {
    /// `organization-models`: aliases of the model actions of `organizations`.
    pub enum AliasCommand {
        /// List the organization's model definitions (alias of `organizations list-models`)
        ListModels(List),
        /// Create or fully replace an organization model by modelName (alias of `organizations
        /// upsert`)
        #[command(after_help = UPSERT_AFTER_HELP)]
        Upsert(Upsert),
        /// Get an organization model or one maintained by Langfuse (alias of `organizations
        /// get-model`)
        GetModel(Get),
        /// Delete an organization model (alias of `organizations delete-model`)
        DeleteModel(Delete),
    }
}
