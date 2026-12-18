//! Explore the unstable Topics API: list facets, topic maps, topics,
//! summaries and assignments.
//!
//! **Read-only:** writes no data. Topics must be enabled on the project;
//! when it is not, the example prints a message and exits cleanly.
//!
//! **Needs:** the `unstable` feature.
//!
//! ```sh
//! LANGFUSE_PUBLIC_KEY=pk-lf-... LANGFUSE_SECRET_KEY=sk-lf-... \
//!   cargo run --example unstable_topics --features unstable
//! ```

use langfuse_rust_sdk::api::unstable_topics::{
    GetTopicParams, ListTopicAssignmentsParams, ListTopicFacetsParams, ListTopicMapsParams,
    ListTopicSummariesParams, ListTopicsParams,
};
use langfuse_rust_sdk::models::unstable_topics::TopicsOrderBy;
use langfuse_rust_sdk::{ClientConfig, LangfuseClient, LangfuseError};

type BoxError = Box<dyn std::error::Error>;

#[tokio::main]
async fn main() -> Result<(), BoxError> {
    let _ = dotenvy::dotenv();
    let client = LangfuseClient::new(ClientConfig::from_env()?)?;

    // --- LIST FACETS ---
    println!("Listing topic facets...");
    let facets = match client
        .unstable_topics
        .list_facets(&ListTopicFacetsParams {
            limit: Some(10),
            ..Default::default()
        })
        .await
    {
        Ok(f) => f,
        Err(LangfuseError::NotFound { message, .. }) => {
            println!("  Topics is not available for this project: {message}");
            println!("  Enable Topics in your Langfuse project settings to use this example.");
            return Ok(());
        }
        Err(e) => return Err(e.into()),
    };
    println!(
        "  {} facets (page 1 of {})",
        facets.data.len(),
        facets.meta.total_pages
    );
    for f in &facets.data {
        println!(
            "    - {} (id: {}, active: {}, built-in: {})",
            f.name, f.id, f.active, f.is_built_in
        );
    }

    // --- GET FACET ---
    if let Some(first) = facets.data.first() {
        println!("\nFetching facet '{}'...", first.name);
        let detail = client.unstable_topics.get_facet(&first.id).await?;
        let facet = &detail.facet;
        println!("  Name:        {}", facet.name);
        println!("  Description: {}", facet.description);
        println!("  Version:     {}", facet.version);
        println!("  Live maps:   {:?}", facet.live_map_ids);
        // Servers older than the 2026-12-18 spec return no output settings.
        if let Some(config) = &detail.output_config {
            println!("  Clustering:  {:?}", config.clustering.mode);
        }
        let labels = detail
            .output_definition
            .as_ref()
            .and_then(|d| d.labels.as_ref())
            .map(|l| l.options.len())
            .unwrap_or(0);
        println!("  Labels:      {labels}");
    }

    // --- LIST MAPS ---
    println!("\nListing topic maps...");
    let maps = client
        .unstable_topics
        .list_maps(&ListTopicMapsParams {
            limit: Some(10),
            ..Default::default()
        })
        .await?;
    println!("  {} maps", maps.data.len());
    for m in &maps.data {
        println!(
            "    - {} (id: {}, kind: {:?}, facets: {})",
            m.name,
            m.id,
            m.kind,
            m.facet_ids.len()
        );
    }

    // --- GET MAP ---
    if let Some(first_map) = maps.data.first() {
        println!("\nFetching map '{}'...", first_map.name);
        let detail = client
            .unstable_topics
            .get_map(&first_map.id, &Default::default())
            .await?;
        let map = &detail.map;
        println!("  Name:     {}", map.name);
        println!("  Filters:  {}", map.filter.len());
        for f in &map.facets {
            println!("  Facet {}: {} topics", f.facet_name, f.topic_count);
        }
        // Live maps only; servers older than the 2026-12-18 spec return none.
        if let Some(refresh) = &detail.refresh {
            match refresh.available_at {
                Some(at) => println!("  Refresh:  running {}, next at {at}", refresh.running),
                None => println!("  Refresh:  running {}, available now", refresh.running),
            }
        }
    }

    // --- LIST TOPICS ---
    println!("\nListing topics (last 7 days, by trace count)...");
    let now = chrono::Utc::now();
    let from = now - chrono::Duration::days(7);
    let topics = client
        .unstable_topics
        .list(&ListTopicsParams {
            from_timestamp: Some(from.to_rfc3339()),
            to_timestamp: Some(now.to_rfc3339()),
            order_by: Some(TopicsOrderBy::TraceCountDesc),
            limit: Some(10),
            ..Default::default()
        })
        .await?;
    match &topics.window {
        Some(window) => println!(
            "  {} topics, window {} .. {}",
            topics.data.len(),
            window.from.format("%Y-%m-%d"),
            window.to.format("%Y-%m-%d")
        ),
        None => println!(
            "  {} topics (maps with distinct windows)",
            topics.data.len()
        ),
    }
    for t in &topics.data {
        println!(
            "    - {} (traces: {}, facet: {}, map: {})",
            t.name,
            t.trace_count,
            t.facet.name,
            t.map_name.as_deref().unwrap_or("-")
        );
    }

    // --- GET TOPIC ---
    // Servers older than the 2026-12-04 spec return no stable id.
    if let Some((first_topic, stable_id)) = topics
        .data
        .first()
        .and_then(|t| t.stable_id.as_deref().map(|id| (t, id)))
    {
        println!("\nFetching topic '{}'...", first_topic.name);
        let topic = client
            .unstable_topics
            .get(
                stable_id,
                &GetTopicParams {
                    from_timestamp: Some(from.to_rfc3339()),
                    to_timestamp: Some(now.to_rfc3339()),
                    map_id: first_topic.map_id.clone(),
                    ..Default::default()
                },
            )
            .await?;
        println!("  Name:        {}", topic.topic.name);
        println!("  Description: {}", topic.topic.description);
        println!("  Traces:      {}", topic.topic.trace_count);
        println!("  In map:      {}", topic.in_current_map);
    }

    // --- LIST SUMMARIES ---
    println!("\nListing topic summaries (first page)...");
    let summaries = client
        .unstable_topics
        .list_summaries(&ListTopicSummariesParams {
            from_timestamp: Some(from.to_rfc3339()),
            to_timestamp: Some(now.to_rfc3339()),
            limit: Some(5),
            ..Default::default()
        })
        .await?;
    println!("  {} summaries", summaries.data.len());
    for s in &summaries.data {
        println!(
            "    - trace {} ({:?}): {}",
            &s.trace_id[..8.min(s.trace_id.len())],
            s.state,
            s.summary.as_deref().unwrap_or("(no summary)")
        );
    }
    if summaries.meta.cursor.is_some() {
        println!("  (more pages available)");
    }

    // --- LIST ASSIGNMENTS ---
    println!("\nListing topic assignments (first page)...");
    let assignments = client
        .unstable_topics
        .list_assignments(&ListTopicAssignmentsParams {
            from_timestamp: Some(from.to_rfc3339()),
            to_timestamp: Some(now.to_rfc3339()),
            limit: Some(5),
            ..Default::default()
        })
        .await?;
    println!("  {} assignments", assignments.data.len());
    for a in &assignments.data {
        let topic_name = a
            .topic
            .as_ref()
            .map(|t| t.name.as_str())
            .unwrap_or("(outlier)");
        println!(
            "    - trace {} -> {:?} ({})",
            &a.trace_id[..8.min(a.trace_id.len())],
            a.status,
            topic_name
        );
    }

    println!("\nDone!");
    Ok(())
}
