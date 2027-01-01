use active_model_rs::{Inflections, ModelName};

fn main() {
    let name = ModelName::new("BlogPost");
    assert_eq!(name.to_s(), "BlogPost");
    assert_eq!(name.cache_key(), "blog_posts");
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
    assert_eq!(ModelName::new("Analysis").plural, "analyses");
    assert_eq!(ModelName::new("Analyses").plural, "analyses");
    assert_eq!(ModelName::new("Quiz").plural, "quizzes");
    assert_eq!(ModelName::new("Address").plural, "addresses");
    assert_eq!(ModelName::new("Users").plural, "users");
    assert_eq!(ModelName::new("Hero").plural, "heroes");

    let mut inflections = Inflections::new();
    inflections.irregular("octopus", "octopodes");
    inflections.uncountable("equipment");
    inflections
        .plural_rule(r"^(cactus)$", "${1}es")
        .expect("plural regex is valid");
    let octopus = ModelName::with_inflection_set("Octopus", &inflections);
    assert_eq!(octopus.collection, "octopodes");
    assert_eq!(
        ModelName::with_inflection_set("Cactus", &inflections).collection,
        "cactuses"
    );
    assert_eq!(inflections.pluralize("equipment"), "equipment");
    inflections.irregular_for_locale("x", "person", "persons");
    inflections.add_locale_fallback("x-test", "x");
    assert_eq!(
        ModelName::with_locale_inflections("Person", "x-test", &inflections).collection,
        "persons"
    );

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
