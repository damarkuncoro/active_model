use active_model_rs::ModelName;

fn main() {
    let name = ModelName::new("BlogPost");
    println!("Type: {}", name.name);
    println!("Singular: {}", name.singular);
    println!("Collection: {}", name.collection);
    println!("Human: {}", name.human);
    println!("Route key: {}", name.route_key);
    let person = ModelName::with_inflections("Person", "person", "people");
    assert_eq!(person.route_key, "people");
    println!("Irregular plural route: {}", person.route_key);
    assert_eq!(ModelName::new("Person").plural, "people");
    assert_eq!(ModelName::new("Child").plural, "children");
    assert_eq!(ModelName::new("Sheep").plural, "sheep");
    assert_eq!(ModelName::new("Boy").plural, "boys");

    let series = ModelName::with_inflections("Series", "series", "series");
    assert_eq!(series.route_key, "series_index");
    assert_eq!(series.singular_route_key, "series");
    assert!(series.is_uncountable());
    println!("Uncountable route: {}", series.route_key);

    let http_status = ModelName::new("HTTPStatus");
    assert_eq!(http_status.singular, "http_status");
    assert_eq!(http_status.human, "Http status");
    println!("Acronym name: {}", http_status.singular);

    let namespaced = ModelName::with_namespace("Admin::User", "Admin");
    assert_eq!(namespaced.param_key, "user");
    assert_eq!(namespaced.collection, "admin/users");
    assert_eq!(namespaced.route_key, "users");
    assert_eq!(namespaced.i18n_key, "admin/user");
    assert!(!namespaced.is_uncountable());
    println!("Namespaced collection: {}", namespaced.collection);

    let namespaced_person =
        ModelName::with_namespaced_inflections("Admin::Person", "Admin", "person", "people");
    assert_eq!(namespaced_person.collection, "admin/people");
    assert_eq!(namespaced_person.route_key, "people");
    assert_eq!(namespaced_person.param_key, "person");
    assert_eq!(namespaced_person.i18n_key, "admin/person");
}
