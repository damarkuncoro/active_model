use active_model_rs::{AssociationIndex, BelongsTo, HasMany, HasOne};

#[derive(Debug, PartialEq)]
struct Account {
    id: u64,
    name: String,
    directory_id: Option<u64>,
}

#[derive(Debug, PartialEq)]
struct Address {
    id: u64,
    city: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut accounts = AssociationIndex::<u64, Account>::new();
    accounts.insert(
        7,
        Account {
            id: 7,
            name: String::from("Ayu"),
            directory_id: None,
        },
    );
    accounts.insert(
        8,
        Account {
            id: 8,
            name: String::from("Raka"),
            directory_id: None,
        },
    );
    assert!(accounts.contains_key(&7));
    assert_eq!(accounts.len(), 2);
    if let Some(account) = accounts.get_mut(&8) {
        account.name.push_str(" Kurniawan");
    }

    let owner = BelongsTo::<Account, u64>::new(Some(7));
    assert_eq!(
        owner
            .resolve(&accounts)
            .map(|account| account.name.as_str()),
        Some("Ayu")
    );

    let mut members = HasMany::<Account, u64>::new(vec![7]);
    assert!(members.add_key(8));
    assert!(!members.add_key(8));
    let missing_inverse = members.sync_inverse(&mut accounts, 100, |account, directory_id| {
        account.directory_id = Some(directory_id);
    });
    assert!(missing_inverse.is_empty());
    assert_eq!(
        accounts.get(&7).and_then(|account| account.directory_id),
        Some(100)
    );
    assert_eq!(serde_json::to_string(&owner)?, "{\"foreign_key\":7}");
    assert_eq!(serde_json::to_string(&members)?, "{\"foreign_keys\":[7,8]}");
    let decoded_owner: BelongsTo<Account, u64> = serde_json::from_str("{\"foreign_key\":7}")?;
    assert_eq!(
        decoded_owner.resolve(&accounts).map(|account| account.id),
        Some(7)
    );
    assert_eq!(
        members
            .resolve(&accounts)
            .into_iter()
            .flatten()
            .map(|account| account.name.as_str())
            .collect::<Vec<_>>(),
        vec!["Ayu", "Raka Kurniawan"]
    );
    assert!(members.remove_with_inverse(&8, &mut accounts, |account| {
        account.directory_id = None;
    }));
    assert_eq!(members.keys(), &[7]);
    assert_eq!(
        accounts.get(&8).and_then(|account| account.directory_id),
        None
    );

    let mut addresses = AssociationIndex::<u64, Address>::new();
    addresses.insert(
        21,
        Address {
            id: 21,
            city: String::from("Bandung"),
        },
    );
    let primary_address = HasOne::<Address, u64>::new(Some(21));
    assert_eq!(
        primary_address
            .resolve(&addresses)
            .map(|address| address.city.as_str()),
        Some("Bandung")
    );

    let missing = BelongsTo::<Account, u64>::new(Some(999));
    assert!(missing.resolve(&accounts).is_none());
    assert!(!missing.is_resolved(&accounts));
    let unresolved_members = HasMany::<Account, u64>::new(vec![7, 999]);
    assert_eq!(unresolved_members.missing_keys(&accounts), vec![&999]);
    println!("belongs_to, has_one, and has_many resolved through in-memory indexes");
    Ok(())
}
