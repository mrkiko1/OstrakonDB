use utoipa::openapi::OpenApi;
use utoipa::openapi::path::Operation;

/// Handlers in different modules share names like `list`; each operation id becomes
/// `<tag>_<name>`, so generated clients get one name per route.
pub fn qualify_operation_ids(doc: &mut OpenApi) {
    for item in doc.paths.paths.values_mut() {
        let operations: [&mut Option<Operation>; 4] = [&mut item.get, &mut item.post, &mut item.put, &mut item.delete];
        for op in operations.into_iter().flatten() {
            let tag = op.tags.as_ref().and_then(|t| t.first()).cloned().unwrap_or_default();
            if let Some(id) = &op.operation_id {
                op.operation_id = Some(format!("{tag}_{id}"));
            }
        }
    }
}
