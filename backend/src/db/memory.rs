use async_trait::async_trait;
use dashmap::DashMap;

use crate::db::Repository;
use crate::domain::models::{NicheRecord, Organization, User};
use crate::domain::types::{NicheId, OrgId, UserId};
use crate::error::AppError;

/// Thread-safe in-memory repository for deterministic security integration tests
/// and zero-dependency local demo mode.
#[derive(Default, Clone)]
pub struct InMemoryRepository {
    orgs: std::sync::Arc<DashMap<OrgId, Organization>>,
    users: std::sync::Arc<DashMap<UserId, User>>,
    niches: std::sync::Arc<DashMap<NicheId, NicheRecord>>,
}

impl InMemoryRepository {
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait]
impl Repository for InMemoryRepository {
    async fn create_organization(&self, org: Organization) -> Result<Organization, AppError> {
        self.orgs.insert(org.id, org.clone());
        Ok(org)
    }

    async fn find_organization(&self, org_id: OrgId) -> Result<Option<Organization>, AppError> {
        Ok(self.orgs.get(&org_id).map(|entry| entry.value().clone()))
    }

    async fn create_user(&self, user: User) -> Result<User, AppError> {
        let exists = self
            .users
            .iter()
            .any(|u| u.value().email.eq_ignore_ascii_case(&user.email));
        if exists {
            return Err(AppError::Conflict(
                "Email is already registered.".to_owned(),
            ));
        }
        self.users.insert(user.id, user.clone());
        Ok(user)
    }

    async fn find_user_by_email(&self, email: &str) -> Result<Option<User>, AppError> {
        Ok(self
            .users
            .iter()
            .find(|u| u.value().email.eq_ignore_ascii_case(email))
            .map(|entry| entry.value().clone()))
    }

    async fn find_user_by_id(&self, user_id: UserId) -> Result<Option<User>, AppError> {
        Ok(self.users.get(&user_id).map(|entry| entry.value().clone()))
    }

    async fn list_niches(&self, org_id: OrgId) -> Result<Vec<NicheRecord>, AppError> {
        let mut results: Vec<NicheRecord> = self
            .niches
            .iter()
            .filter(|entry| entry.value().org_id == org_id)
            .map(|entry| entry.value().clone())
            .collect();
        results.sort_by_key(|a| std::cmp::Reverse(a.updated_at));
        Ok(results)
    }

    async fn get_niche(
        &self,
        org_id: OrgId,
        niche_id: NicheId,
    ) -> Result<Option<NicheRecord>, AppError> {
        Ok(self
            .niches
            .get(&niche_id)
            .filter(|entry| entry.value().org_id == org_id)
            .map(|entry| entry.value().clone()))
    }

    async fn niche_exists_globally(&self, niche_id: NicheId) -> Result<bool, AppError> {
        Ok(self.niches.contains_key(&niche_id))
    }

    async fn create_niche(&self, niche: NicheRecord) -> Result<NicheRecord, AppError> {
        self.niches.insert(niche.id, niche.clone());
        Ok(niche)
    }

    async fn update_niche(&self, niche: NicheRecord) -> Result<NicheRecord, AppError> {
        let mut entry = self.niches.get_mut(&niche.id).ok_or(AppError::NotFound)?;
        if entry.org_id != niche.org_id {
            return Err(AppError::Forbidden);
        }
        *entry = niche.clone();
        Ok(niche)
    }

    async fn delete_niche(&self, org_id: OrgId, niche_id: NicheId) -> Result<bool, AppError> {
        if let Some(existing) = self.niches.get(&niche_id) {
            if existing.org_id != org_id {
                return Err(AppError::Forbidden);
            }
        } else {
            return Ok(false);
        }
        Ok(self.niches.remove(&niche_id).is_some())
    }
}
