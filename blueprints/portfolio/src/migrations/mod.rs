pub mod m20260701000000_create_portfolio_tables;
pub mod m20260919000000_refresh_showcase;
pub mod m20261217000000_update_showcase_versions;
pub mod m20261218000000_update_framework_showcase_version;
pub mod m20261225000000_update_versions_to_rc2;
pub mod m20261226000000_update_versions_to_13_1_0;

pub fn get_migrations() -> Vec<Box<dyn rullst::db::schema::Migration>> {
    vec![
        Box::new(m20260701000000_create_portfolio_tables::CreatePortfolioTables),
        Box::new(m20260919000000_refresh_showcase::RefreshShowcase),
        Box::new(m20261217000000_update_showcase_versions::UpdateShowcaseVersions),
        Box::new(m20261218000000_update_framework_showcase_version::UpdateFrameworkShowcaseVersion),
        Box::new(m20261225000000_update_versions_to_rc2::UpdateVersionsToRc2),
        Box::new(m20261226000000_update_versions_to_13_1_0::UpdateVersionsTo1310),
    ]
}
