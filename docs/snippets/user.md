# Reading users and groups

```rust,ignore
use sinf::user::{Groups, Users};

let users = Users::new_with_refreshed_list()?;
for user in &users {
    println!("{} ({:?})", user.name(), user.id());
    if let Some(group) = users.get_user_by_id(user.id()) {
        println!("group: {:?}", group.name());
    }
}

let groups = Groups::new_with_refreshed_list()?;
for group in &groups {
    println!("{} ({:?})", group.name(), group.id());
}
```
