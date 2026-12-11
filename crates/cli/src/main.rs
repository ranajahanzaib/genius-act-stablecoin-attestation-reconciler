use reserveledger_domain::{Money, reconcile};
use reserveledger_edgar::{ConditionalRequest, FetchOutcome, SecClient, store_snapshot};
use std::env;
use std::path::Path;

fn reconcile_command(args: impl Iterator<Item = String>) {
    let mut options = std::collections::HashMap::new();
    let mut args = args;
    while let Some(key) = args.next() {
        if !key.starts_with("--") {
            eprintln!("unexpected argument: {key}");
            std::process::exit(2);
        }
        let Some(value) = args.next() else {
            eprintln!("missing value for {key}");
            std::process::exit(2);
        };
        if options.insert(key, value).is_some() {
            eprintln!("duplicate option");
            std::process::exit(2);
        }
    }
    let parse = |key: &str| -> Option<Money> {
        options.get(key).map(|s| match Money::parse_decimal(s) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("{key}: {e}");
                std::process::exit(2);
            }
        })
    };
    let required = |key: &str| options.get(key).map(String::as_str).unwrap_or("");
    let (Some(reserves), Some(liabilities)) = (parse("--reserves"), parse("--liabilities")) else {
        println!(
            "{}",
            serde_json::json!({"status":"NOT_EVALUATED","reason":"Provide both --reserves and --liabilities."})
        );
        std::process::exit(2);
    };
    if required("--reserve-scope").is_empty()
        || required("--liability-scope").is_empty()
        || required("--reserve-as-of").is_empty()
        || required("--liability-as-of").is_empty()
    {
        eprintln!(
            "Provide --reserve-scope, --liability-scope, --reserve-as-of, and --liability-as-of."
        );
        std::process::exit(2);
    }
    if required("--reserve-scope") != required("--liability-scope")
        || required("--reserve-as-of") != required("--liability-as-of")
    {
        println!(
            "{}",
            serde_json::json!({"status":"NOT_COMPARABLE","reason":"Amounts must have matching scope and as-of dates."})
        );
        return;
    }
    let result = reconcile(Some(reserves), Some(liabilities)).unwrap();
    println!(
        "{}",
        serde_json::json!({"status":"EVALUATED","reserve_amount":result.reserves.decimal_string(),"liability_amount":result.liabilities.decimal_string(),"surplus":result.surplus.decimal_string(),"shortfall":result.shortfall.decimal_string()})
    );
}

async fn sync_command() {
    let Ok(user_agent) = env::var("SEC_USER_AGENT") else {
        eprintln!(
            "SEC_USER_AGENT is required. Set it to the application name plus your real contact email before requesting SEC data."
        );
        std::process::exit(2);
    };
    let client = match SecClient::new(&user_agent) {
        Ok(client) => client,
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(2);
        }
    };
    let fetched = match client
        .discover_latest_dataset(&ConditionalRequest::default())
        .await
    {
        Ok(value) => value,
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(2);
        }
    };
    let FetchOutcome::Downloaded {
        url,
        content_type,
        etag,
        last_modified,
        bytes,
    } = fetched
    else {
        eprintln!(
            "SEC reported the dataset page unchanged but no local page cache is available; run sync without cache validators."
        );
        std::process::exit(2);
    };
    match store_snapshot(
        Path::new("data/artifacts"),
        &url,
        content_type,
        etag,
        last_modified,
        &bytes,
    ) {
        Ok(snapshot) => println!(
            "{}",
            serde_json::to_string_pretty(&snapshot).expect("serialize sync result")
        ),
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(2);
        }
    }
}

#[tokio::main]
async fn main() {
    let command = env::args().nth(1).unwrap_or_else(|| "help".into());
    match command.as_str() {
        "reconcile" => {
            reconcile_command(env::args().skip(2));
        }
        "sync" => {
            sync_command().await;
        }
        "report" => {
            let result = reconcile(None, None);
            println!(
                "{}",
                serde_json::to_string_pretty(&result).expect("serialize report")
            );
            std::process::exit(2);
        }
        _ => println!(
            "ReserveLedger CLI\n\nCommands:\n  sync        Download and parse the latest SEC N-MFP dataset\n  reconcile   Run exact reserve coverage arithmetic\n  report      Not implemented\n\nSEC sync requires SEC_USER_AGENT with a real contact email. Missing evidence remains unknown."
        ),
    }
}
