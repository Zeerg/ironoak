use std::{collections::BTreeMap, sync::RwLock};

use crate::{
    error::ApiError,
    model::{Product, ProductInput, ProductPage, ProductQuery},
};

#[derive(Default)]
pub struct CatalogState {
    catalog: RwLock<Catalog>,
}

#[derive(Default)]
struct Catalog {
    last_id: u64,
    products: BTreeMap<u64, Product>,
}

impl CatalogState {
    pub(crate) fn create(&self, input: ProductInput) -> Result<Product, ApiError> {
        let input = validate(input)?;
        let mut catalog = self.catalog.write().map_err(|_| ApiError::internal())?;
        let id = catalog
            .last_id
            .checked_add(1)
            .ok_or_else(ApiError::internal)?;
        let product = product(id, input);
        catalog.products.insert(id, product.clone());
        catalog.last_id = id;
        Ok(product)
    }

    pub(crate) fn list(&self, query: ProductQuery) -> Result<ProductPage, ApiError> {
        let offset = query.offset.unwrap_or(0);
        let limit = query.limit.unwrap_or(20);
        if !(1..=100).contains(&limit) {
            return Err(ApiError::invalid("limit must be from 1 through 100."));
        }
        let category = query.category.map(|value| value.trim().to_lowercase());
        let search = query.q.unwrap_or_default().trim().to_lowercase();
        let catalog = self.catalog.read().map_err(|_| ApiError::internal())?;
        let mut page = ProductPage {
            data: Vec::new(),
            total: 0,
            offset,
            limit,
        };
        for product in catalog.products.values() {
            if category
                .as_ref()
                .is_some_and(|value| &product.category != value)
                || query
                    .in_stock
                    .is_some_and(|value| product.in_stock != value)
                || (!search.is_empty() && !product.name.to_lowercase().contains(&search))
            {
                continue;
            }
            if page.total >= offset && page.data.len() < limit {
                page.data.push(product.clone());
            }
            page.total += 1;
        }
        Ok(page)
    }

    pub(crate) fn get(&self, id: u64) -> Result<Product, ApiError> {
        self.catalog
            .read()
            .map_err(|_| ApiError::internal())?
            .products
            .get(&id)
            .cloned()
            .ok_or_else(|| ApiError::missing(id))
    }

    pub(crate) fn replace(&self, id: u64, input: ProductInput) -> Result<Product, ApiError> {
        let input = validate(input)?;
        let mut catalog = self.catalog.write().map_err(|_| ApiError::internal())?;
        let entry = catalog
            .products
            .get_mut(&id)
            .ok_or_else(|| ApiError::missing(id))?;
        *entry = product(id, input);
        Ok(entry.clone())
    }

    pub(crate) fn delete(&self, id: u64) -> Result<(), ApiError> {
        self.catalog
            .write()
            .map_err(|_| ApiError::internal())?
            .products
            .remove(&id)
            .map(|_| ())
            .ok_or_else(|| ApiError::missing(id))
    }
}

fn product(id: u64, input: ProductInput) -> Product {
    Product {
        id,
        name: input.name,
        category: input.category,
        price_cents: input.price_cents,
        in_stock: input.in_stock,
    }
}

fn validate(mut input: ProductInput) -> Result<ProductInput, ApiError> {
    input.name = input.name.trim().to_owned();
    input.category = input.category.trim().to_lowercase();
    if input.name.is_empty() || input.name.chars().count() > 120 {
        return Err(ApiError::invalid(
            "name must contain from 1 through 120 characters.",
        ));
    }
    if input.category.is_empty() || input.category.chars().count() > 40 {
        return Err(ApiError::invalid(
            "category must contain from 1 through 40 characters.",
        ));
    }
    if input.price_cents > 1_000_000_000 {
        return Err(ApiError::invalid(
            "price_cents must be from 0 through 1000000000.",
        ));
    }
    Ok(input)
}
