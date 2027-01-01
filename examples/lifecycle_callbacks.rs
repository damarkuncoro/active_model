use active_model_rs::CallbackChain;

struct Record {
    trace: Vec<&'static str>,
    abort: bool,
}

fn main() {
    let mut callbacks = CallbackChain::default();
    callbacks.before("create", |record: &mut Record| {
        record.trace.push("before");
        !record.abort
    });
    callbacks.before_if(
        "create",
        |record: &Record| !record.abort,
        |record: &mut Record| {
            record.trace.push("before_if");
            true
        },
    );
    callbacks.before_unless(
        "create",
        |record: &Record| record.abort,
        |record: &mut Record| {
            record.trace.push("before_unless");
            true
        },
    );
    callbacks.around("create", |record: &mut Record, next| {
        record.trace.push("around before");
        let continued = next(record);
        record.trace.push("around after");
        continued
    });
    callbacks.around_if(
        "create",
        |record: &Record| !record.abort,
        |record: &mut Record, next| {
            record.trace.push("around_if before");
            let continued = next(record);
            record.trace.push("around_if after");
            continued
        },
    );
    callbacks.around_unless(
        "create",
        |record: &Record| record.abort,
        |record: &mut Record, next| {
            record.trace.push("around_unless before");
            let continued = next(record);
            record.trace.push("around_unless after");
            continued
        },
    );
    callbacks.after("create", |record: &mut Record| {
        record.trace.push("after");
    });
    callbacks.after_if(
        "create",
        |record: &Record| record.trace.contains(&"action"),
        |record: &mut Record| record.trace.push("after_if"),
    );
    callbacks.after_unless(
        "create",
        |record: &Record| record.abort,
        |record: &mut Record| record.trace.push("after_unless"),
    );
    callbacks.prepend_before("create", |record: &mut Record| {
        record.trace.push("prepend_before");
        true
    });

    let mut record = Record {
        trace: Vec::new(),
        abort: false,
    };
    assert!(callbacks.run("create", &mut record, |record| {
        record.trace.push("action");
        true
    }));
    assert_eq!(
        record.trace,
        [
            "prepend_before",
            "before",
            "before_if",
            "before_unless",
            "around before",
            "around_if before",
            "around_unless before",
            "action",
            "around_unless after",
            "around_if after",
            "around after",
            "after_unless",
            "after_if",
            "after"
        ]
    );

    let mut blocked = Record {
        trace: Vec::new(),
        abort: true,
    };
    assert!(!callbacks.run("create", &mut blocked, |record| {
        record.trace.push("action");
        true
    }));
    assert_eq!(blocked.trace, ["prepend_before", "before"]);
    println!("Callback order and abort behavior verified");
}
