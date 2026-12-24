use crate::models::*;
use crate::DbPool;
use chrono::{DateTime, Utc};
use uuid::Uuid;

// ── App Queries ──

pub async fn create_app(pool: &DbPool, app: &AppRow) -> Result<AppRow, sqlx::Error> {
    sqlx::query_as::<_, AppRow>(
        r#"INSERT INTO apps (id, name, description, owner_id, api_key_hash, api_secret_hash, active, max_channels, max_participants_per_channel, max_concurrent_sessions, monthly_participant_minutes, created_at, updated_at)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
           RETURNING *"#
    )
    .bind(app.id).bind(&app.name).bind(&app.description).bind(app.owner_id)
    .bind(&app.api_key_hash).bind(&app.api_secret_hash).bind(app.active)
    .bind(app.max_channels).bind(app.max_participants_per_channel)
    .bind(app.max_concurrent_sessions).bind(app.monthly_participant_minutes)
    .bind(app.created_at).bind(app.updated_at)
    .fetch_one(pool).await
}

pub async fn get_app(pool: &DbPool, id: Uuid) -> Result<Option<AppRow>, sqlx::Error> {
    sqlx::query_as::<_, AppRow>("SELECT * FROM apps WHERE id = $1 AND active = true")
        .bind(id)
        .fetch_optional(pool)
        .await
}

/// Like [`get_app`] but also returns deactivated applications (their usage history stays
/// readable for billing).
pub async fn get_app_any(pool: &DbPool, id: Uuid) -> Result<Option<AppRow>, sqlx::Error> {
    sqlx::query_as::<_, AppRow>("SELECT * FROM apps WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await
}

pub async fn list_apps(pool: &DbPool, limit: i64, offset: i64) -> Result<Vec<AppRow>, sqlx::Error> {
    sqlx::query_as::<_, AppRow>(
        "SELECT * FROM apps WHERE active = true ORDER BY created_at DESC LIMIT $1 OFFSET $2",
    )
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await
}

pub async fn count_apps(pool: &DbPool) -> Result<i64, sqlx::Error> {
    let row: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM apps WHERE active = true")
        .fetch_one(pool)
        .await?;
    Ok(row.0)
}

pub async fn update_app_key_hash(
    pool: &DbPool,
    app_id: uuid::Uuid,
    key_hash: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE apps SET api_key_hash = $1, updated_at = NOW() WHERE id = $2")
        .bind(key_hash)
        .bind(app_id)
        .execute(pool)
        .await?;
    Ok(())
}

/// Editable application settings for [`update_app`]; `None` keeps the current value.
#[derive(Debug, Clone, Default)]
pub struct AppUpdate<'a> {
    pub name: Option<&'a str>,
    pub description: Option<Option<&'a str>>,
    pub max_channels: Option<i32>,
    pub max_participants_per_channel: Option<i32>,
    pub max_concurrent_sessions: Option<i32>,
    pub monthly_participant_minutes: Option<i64>,
}

/// Updates an app's editable settings.
pub async fn update_app(
    pool: &DbPool,
    app_id: uuid::Uuid,
    update: AppUpdate<'_>,
) -> Result<Option<AppRow>, sqlx::Error> {
    sqlx::query_as::<_, AppRow>(
        r#"UPDATE apps SET
               name = COALESCE($2, name),
               description = CASE WHEN $3 THEN $4 ELSE description END,
               max_channels = COALESCE($5, max_channels),
               max_participants_per_channel = COALESCE($6, max_participants_per_channel),
               max_concurrent_sessions = COALESCE($7, max_concurrent_sessions),
               monthly_participant_minutes = COALESCE($8, monthly_participant_minutes),
               updated_at = NOW()
           WHERE id = $1 AND active = true
           RETURNING *"#,
    )
    .bind(app_id)
    .bind(update.name)
    .bind(update.description.is_some())
    .bind(update.description.flatten())
    .bind(update.max_channels)
    .bind(update.max_participants_per_channel)
    .bind(update.max_concurrent_sessions)
    .bind(update.monthly_participant_minutes)
    .fetch_optional(pool)
    .await
}

pub async fn delete_app(pool: &DbPool, app_id: uuid::Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE apps SET active = false, updated_at = NOW() WHERE id = $1")
        .bind(app_id)
        .execute(pool)
        .await?;
    Ok(())
}

// ── User Queries ──

pub async fn upsert_user(pool: &DbPool, user: &UserRow) -> Result<UserRow, sqlx::Error> {
    sqlx::query_as::<_, UserRow>(
        r#"INSERT INTO users (id, app_id, external_id, display_name, metadata, is_banned, device_ids, total_session_minutes, created_at, updated_at)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
           ON CONFLICT (app_id, external_id) DO UPDATE SET
             display_name = EXCLUDED.display_name,
             metadata = COALESCE(EXCLUDED.metadata, users.metadata),
             updated_at = NOW()
           RETURNING *"#
    )
    .bind(user.id).bind(user.app_id).bind(&user.external_id).bind(&user.display_name)
    .bind(&user.metadata).bind(user.is_banned).bind(&user.device_ids)
    .bind(user.total_session_minutes).bind(user.created_at).bind(user.updated_at)
    .fetch_one(pool).await
}

pub async fn get_user(
    pool: &DbPool,
    app_id: Uuid,
    id: Uuid,
) -> Result<Option<UserRow>, sqlx::Error> {
    sqlx::query_as::<_, UserRow>("SELECT * FROM users WHERE app_id = $1 AND id = $2")
        .bind(app_id)
        .bind(id)
        .fetch_optional(pool)
        .await
}

pub async fn get_user_by_external_id(
    pool: &DbPool,
    app_id: Uuid,
    external_id: &str,
) -> Result<Option<UserRow>, sqlx::Error> {
    sqlx::query_as::<_, UserRow>("SELECT * FROM users WHERE app_id = $1 AND external_id = $2")
        .bind(app_id)
        .bind(external_id)
        .fetch_optional(pool)
        .await
}

pub async fn search_users(
    pool: &DbPool,
    app_id: Uuid,
    query: &str,
    limit: i64,
    offset: i64,
) -> Result<Vec<UserRow>, sqlx::Error> {
    let pattern = format!("%{}%", query);
    sqlx::query_as::<_, UserRow>(
        "SELECT * FROM users WHERE app_id = $1 AND (display_name ILIKE $2 OR external_id ILIKE $2) ORDER BY created_at DESC LIMIT $3 OFFSET $4"
    )
    .bind(app_id).bind(&pattern).bind(limit).bind(offset)
    .fetch_all(pool).await
}

pub async fn ban_user(
    pool: &DbPool,
    app_id: Uuid,
    user_id: Uuid,
    reason: &str,
    expires_at: Option<DateTime<Utc>>,
) -> Result<u64, sqlx::Error> {
    let r = sqlx::query("UPDATE users SET is_banned = true, ban_reason = $3, ban_expires_at = $4, updated_at = NOW() WHERE app_id = $1 AND id = $2")
        .bind(app_id).bind(user_id).bind(reason).bind(expires_at)
        .execute(pool).await?;
    Ok(r.rows_affected())
}

pub async fn unban_user(pool: &DbPool, app_id: Uuid, user_id: Uuid) -> Result<u64, sqlx::Error> {
    let r = sqlx::query("UPDATE users SET is_banned = false, ban_reason = NULL, ban_expires_at = NULL, updated_at = NOW() WHERE app_id = $1 AND id = $2")
        .bind(app_id).bind(user_id).execute(pool).await?;
    Ok(r.rows_affected())
}

/// Clear `is_banned` on users whose ban has expired. Returns number of rows updated.
pub async fn expire_user_bans(pool: &DbPool) -> Result<u64, sqlx::Error> {
    let r = sqlx::query("UPDATE users SET is_banned = false, ban_reason = NULL, ban_expires_at = NULL, updated_at = NOW() WHERE is_banned = true AND ban_expires_at IS NOT NULL AND ban_expires_at <= NOW()")
        .execute(pool).await?;
    Ok(r.rows_affected())
}

pub async fn add_user_session_minutes(
    pool: &DbPool,
    user_id: Uuid,
    minutes: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE users SET total_session_minutes = total_session_minutes + $2, last_seen_at = NOW(), updated_at = NOW() WHERE id = $1")
        .bind(user_id).bind(minutes).execute(pool).await?;
    Ok(())
}

pub async fn update_user_last_seen(pool: &DbPool, user_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE users SET last_seen_at = NOW(), updated_at = NOW() WHERE id = $1")
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn count_users(pool: &DbPool, app_id: Uuid) -> Result<i64, sqlx::Error> {
    let row: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users WHERE app_id = $1")
        .bind(app_id)
        .fetch_one(pool)
        .await?;
    Ok(row.0)
}

// ── User erasure / export ──

/// Removes a user and everything keyed to them in one transaction: open and past sessions
/// with their memberships, stored chat (sent and received), cross-mute blocks in both
/// directions and recording rows (artifacts are the caller's job). Moderation events about the
/// user and their bans are kept unless `purge_moderation`; reports they filed are anonymised.
/// A tombstone is written so tokens minted before the deletion cannot re-create the user.
/// Returns `None` when the user does not exist in `app_id`.
pub async fn erase_user(
    pool: &DbPool,
    app_id: Uuid,
    user_id: Uuid,
    purge_moderation: bool,
) -> Result<Option<UserErasureCounts>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let exists: Option<(Uuid,)> =
        sqlx::query_as("SELECT id FROM users WHERE app_id = $1 AND id = $2 FOR UPDATE")
            .bind(app_id)
            .bind(user_id)
            .fetch_optional(&mut *tx)
            .await?;
    if exists.is_none() {
        tx.rollback().await?;
        return Ok(None);
    }
    let channel_memberships = delete_user_rows(
        &mut tx,
        "DELETE FROM channel_memberships cm USING channels c \
         WHERE cm.channel_id = c.id AND c.app_id = $1 AND cm.user_id = $2",
        app_id,
        user_id,
    )
    .await?;
    let sessions = delete_user_rows(
        &mut tx,
        "DELETE FROM sessions WHERE app_id = $1 AND user_id = $2",
        app_id,
        user_id,
    )
    .await?;
    let chat_messages = delete_user_rows(
        &mut tx,
        "DELETE FROM chat_messages WHERE app_id = $1 AND (from_user_id = $2 OR to_user_id = $2)",
        app_id,
        user_id,
    )
    .await?;
    sqlx::query(
        "DELETE FROM chat_read_markers WHERE app_id = $1 \
         AND (user_id = $2 OR (kind = 'direct' AND conversation_id = $2))",
    )
    .bind(app_id)
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    let chat_device_cursors = delete_user_rows(
        &mut tx,
        "DELETE FROM chat_device_cursors WHERE app_id = $1 AND user_id = $2",
        app_id,
        user_id,
    )
    .await?;
    sqlx::query("DELETE FROM chat_reactions WHERE app_id = $1 AND user_id = $2")
        .bind(app_id)
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    let user_blocks = delete_user_rows(
        &mut tx,
        "DELETE FROM user_blocks WHERE app_id = $1 AND (user_id = $2 OR blocked_user_id = $2)",
        app_id,
        user_id,
    )
    .await?;
    let recordings = delete_user_rows(
        &mut tx,
        "DELETE FROM recordings WHERE app_id = $1 AND user_id = $2",
        app_id,
        user_id,
    )
    .await?;
    let transcripts = delete_user_rows(
        &mut tx,
        "DELETE FROM transcripts WHERE app_id = $1 AND user_id = $2",
        app_id,
        user_id,
    )
    .await?;
    sqlx::query(
        "UPDATE moderation_events SET reporter_user_id = NULL WHERE app_id = $1 AND reporter_user_id = $2",
    )
    .bind(app_id)
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    let (moderation_events, bans) = if purge_moderation {
        (
            delete_user_rows(
                &mut tx,
                "DELETE FROM moderation_events WHERE app_id = $1 AND target_user_id = $2",
                app_id,
                user_id,
            )
            .await?,
            delete_user_rows(
                &mut tx,
                "DELETE FROM bans WHERE app_id = $1 AND user_id = $2",
                app_id,
                user_id,
            )
            .await?,
        )
    } else {
        (0, 0)
    };
    sqlx::query(
        r#"INSERT INTO user_tombstones (app_id, user_id, deleted_at) VALUES ($1, $2, NOW())
           ON CONFLICT (app_id, user_id) DO UPDATE SET deleted_at = NOW()"#,
    )
    .bind(app_id)
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    let users = delete_user_rows(
        &mut tx,
        "DELETE FROM users WHERE app_id = $1 AND id = $2",
        app_id,
        user_id,
    )
    .await?;
    tx.commit().await?;
    Ok(Some(UserErasureCounts {
        channel_memberships,
        sessions,
        chat_messages,
        chat_device_cursors,
        user_blocks,
        recordings,
        transcripts,
        moderation_events,
        bans,
        users,
    }))
}

async fn delete_user_rows(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    sql: &str,
    app_id: Uuid,
    user_id: Uuid,
) -> Result<u64, sqlx::Error> {
    Ok(sqlx::query(sqlx::AssertSqlSafe(sql.to_owned()))
        .bind(app_id)
        .bind(user_id)
        .execute(&mut **tx)
        .await?
        .rows_affected())
}

/// When `user_id` was erased from `app_id` (most recent erasure), if ever.
pub async fn get_user_tombstone(
    pool: &DbPool,
    app_id: Uuid,
    user_id: Uuid,
) -> Result<Option<DateTime<Utc>>, sqlx::Error> {
    sqlx::query_scalar::<_, DateTime<Utc>>(
        "SELECT deleted_at FROM user_tombstones WHERE app_id = $1 AND user_id = $2",
    )
    .bind(app_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

pub async fn delete_tombstones_before(
    pool: &DbPool,
    cutoff: DateTime<Utc>,
) -> Result<u64, sqlx::Error> {
    let r = sqlx::query("DELETE FROM user_tombstones WHERE deleted_at < $1")
        .bind(cutoff)
        .execute(pool)
        .await?;
    Ok(r.rows_affected())
}

pub async fn export_user_sessions(
    pool: &DbPool,
    app_id: Uuid,
    user_id: Uuid,
    limit: i64,
) -> Result<Vec<SessionRow>, sqlx::Error> {
    sqlx::query_as::<_, SessionRow>(
        "SELECT * FROM sessions WHERE app_id = $1 AND user_id = $2 ORDER BY connected_at DESC LIMIT $3",
    )
    .bind(app_id).bind(user_id).bind(limit)
    .fetch_all(pool).await
}

pub async fn export_user_memberships(
    pool: &DbPool,
    user_id: Uuid,
    limit: i64,
) -> Result<Vec<ChannelMembershipRow>, sqlx::Error> {
    sqlx::query_as::<_, ChannelMembershipRow>(
        "SELECT * FROM channel_memberships WHERE user_id = $1 ORDER BY joined_at DESC LIMIT $2",
    )
    .bind(user_id)
    .bind(limit)
    .fetch_all(pool)
    .await
}

pub async fn export_user_chat_messages(
    pool: &DbPool,
    app_id: Uuid,
    user_id: Uuid,
    limit: i64,
) -> Result<Vec<ChatMessageRow>, sqlx::Error> {
    sqlx::query_as::<_, ChatMessageRow>(
        r#"SELECT * FROM chat_messages WHERE app_id = $1 AND (from_user_id = $2 OR to_user_id = $2)
           ORDER BY sent_at DESC LIMIT $3"#,
    )
    .bind(app_id)
    .bind(user_id)
    .bind(limit)
    .fetch_all(pool)
    .await
}

pub async fn export_user_chat_reactions(
    pool: &DbPool,
    app_id: Uuid,
    user_id: Uuid,
    limit: i64,
) -> Result<Vec<UserReactionRow>, sqlx::Error> {
    sqlx::query_as::<_, UserReactionRow>(
        r#"SELECT message_id, reaction, reacted_at FROM chat_reactions
           WHERE app_id = $1 AND user_id = $2 ORDER BY reacted_at DESC LIMIT $3"#,
    )
    .bind(app_id)
    .bind(user_id)
    .bind(limit)
    .fetch_all(pool)
    .await
}

pub async fn export_user_bans(
    pool: &DbPool,
    app_id: Uuid,
    user_id: Uuid,
    limit: i64,
) -> Result<Vec<BanRow>, sqlx::Error> {
    sqlx::query_as::<_, BanRow>(
        "SELECT * FROM bans WHERE app_id = $1 AND user_id = $2 ORDER BY created_at DESC LIMIT $3",
    )
    .bind(app_id)
    .bind(user_id)
    .bind(limit)
    .fetch_all(pool)
    .await
}

pub async fn export_moderation_events_about(
    pool: &DbPool,
    app_id: Uuid,
    user_id: Uuid,
    limit: i64,
) -> Result<Vec<ModerationEventRow>, sqlx::Error> {
    sqlx::query_as::<_, ModerationEventRow>(
        "SELECT * FROM moderation_events WHERE app_id = $1 AND target_user_id = $2 ORDER BY created_at DESC LIMIT $3",
    )
    .bind(app_id).bind(user_id).bind(limit)
    .fetch_all(pool).await
}

pub async fn export_moderation_events_reported_by(
    pool: &DbPool,
    app_id: Uuid,
    user_id: Uuid,
    limit: i64,
) -> Result<Vec<ModerationEventRow>, sqlx::Error> {
    sqlx::query_as::<_, ModerationEventRow>(
        "SELECT * FROM moderation_events WHERE app_id = $1 AND reporter_user_id = $2 ORDER BY created_at DESC LIMIT $3",
    )
    .bind(app_id).bind(user_id).bind(limit)
    .fetch_all(pool).await
}

pub async fn list_recordings_for_user(
    pool: &DbPool,
    app_id: Uuid,
    user_id: Uuid,
    limit: i64,
) -> Result<Vec<RecordingRow>, sqlx::Error> {
    sqlx::query_as::<_, RecordingRow>(
        "SELECT * FROM recordings WHERE app_id = $1 AND user_id = $2 ORDER BY started_at DESC LIMIT $3",
    )
    .bind(app_id).bind(user_id).bind(limit)
    .fetch_all(pool).await
}

// ── Retention sweeps (batched; each call removes at most `batch` parent rows) ──

/// Session-level advisory lock so a cluster-wide job runs on one node at a time. The lock is
/// tied to `conn`; drop the connection (or call [`advisory_unlock`]) to release it.
pub async fn try_advisory_lock(
    conn: &mut sqlx::PgConnection,
    key: i64,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>("SELECT pg_try_advisory_lock($1)")
        .bind(key)
        .fetch_one(conn)
        .await
}

pub async fn advisory_unlock(conn: &mut sqlx::PgConnection, key: i64) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT pg_advisory_unlock($1)")
        .bind(key)
        .execute(conn)
        .await?;
    Ok(())
}

/// Closed sessions older than `cutoff`, together with their membership rows.
pub async fn delete_closed_sessions_before(
    pool: &DbPool,
    cutoff: DateTime<Utc>,
    batch: i64,
) -> Result<u64, sqlx::Error> {
    let r = sqlx::query(
        r#"WITH victims AS (
               SELECT id FROM sessions WHERE disconnected_at IS NOT NULL AND disconnected_at < $1 LIMIT $2
           ),
           members AS (
               DELETE FROM channel_memberships WHERE session_id IN (SELECT id FROM victims)
           )
           DELETE FROM sessions WHERE id IN (SELECT id FROM victims)"#,
    )
    .bind(cutoff)
    .bind(batch)
    .execute(pool)
    .await?;
    Ok(r.rows_affected())
}

pub async fn delete_resolved_moderation_events_before(
    pool: &DbPool,
    cutoff: DateTime<Utc>,
    batch: i64,
) -> Result<u64, sqlx::Error> {
    let r = sqlx::query(
        r#"DELETE FROM moderation_events WHERE id IN (
               SELECT id FROM moderation_events WHERE resolved_at IS NOT NULL AND resolved_at < $1 LIMIT $2
           )"#,
    )
    .bind(cutoff)
    .bind(batch)
    .execute(pool)
    .await?;
    Ok(r.rows_affected())
}

pub async fn delete_audit_log_before(
    pool: &DbPool,
    cutoff: DateTime<Utc>,
    batch: i64,
) -> Result<u64, sqlx::Error> {
    let r = sqlx::query(
        "DELETE FROM audit_log WHERE id IN (SELECT id FROM audit_log WHERE created_at < $1 LIMIT $2)",
    )
    .bind(cutoff)
    .bind(batch)
    .execute(pool)
    .await?;
    Ok(r.rows_affected())
}

pub async fn delete_analytics_before(
    pool: &DbPool,
    cutoff: DateTime<Utc>,
    batch: i64,
) -> Result<u64, sqlx::Error> {
    let r = sqlx::query(
        r#"DELETE FROM analytics_snapshots WHERE id IN (
               SELECT id FROM analytics_snapshots WHERE timestamp < $1 LIMIT $2
           )"#,
    )
    .bind(cutoff)
    .bind(batch)
    .execute(pool)
    .await?;
    Ok(r.rows_affected())
}

/// Users not seen since `cutoff` (never-seen users count from creation) with no open session
/// and no standing ban, as `(app_id, user_id)`.
pub async fn list_inactive_users(
    pool: &DbPool,
    cutoff: DateTime<Utc>,
    limit: i64,
) -> Result<Vec<(Uuid, Uuid)>, sqlx::Error> {
    sqlx::query_as::<_, (Uuid, Uuid)>(
        r#"SELECT u.app_id, u.id FROM users u
           WHERE COALESCE(u.last_seen_at, u.created_at) < $1
             AND NOT u.is_banned
             AND NOT EXISTS (SELECT 1 FROM sessions s WHERE s.user_id = u.id AND s.disconnected_at IS NULL)
           ORDER BY COALESCE(u.last_seen_at, u.created_at)
           LIMIT $2"#,
    )
    .bind(cutoff)
    .bind(limit)
    .fetch_all(pool)
    .await
}

// ── Channel Queries ──

pub async fn create_channel(pool: &DbPool, ch: &ChannelRow) -> Result<ChannelRow, sqlx::Error> {
    sqlx::query_as::<_, ChannelRow>(
        r#"INSERT INTO channels (id, app_id, name, channel_type, config, max_participants, is_persistent, ad_hoc, active_participants, created_at, updated_at)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
           RETURNING *"#
    )
    .bind(ch.id).bind(ch.app_id).bind(&ch.name).bind(&ch.channel_type)
    .bind(&ch.config).bind(ch.max_participants).bind(ch.is_persistent).bind(ch.ad_hoc)
    .bind(ch.active_participants).bind(ch.created_at).bind(ch.updated_at)
    .fetch_one(pool).await
}

/// Creates an ad-hoc channel or revives a soft-deleted one with the same derived id. Returns
/// `(row, created)`; `created` is false when a live row already existed (concurrent joiners).
/// A live non-ad-hoc row with that id is left untouched and reported as not created.
/// Returns `None` if creation or revival would exceed the app's channel quota.
pub async fn ensure_ad_hoc_channel(
    pool: &DbPool,
    ch: &ChannelRow,
) -> Result<Option<(ChannelRow, bool)>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    // FOR UPDATE cannot lock a missing channel. Serialize first joins on the app row
    // so the next transaction sees the winner before checking the remaining quota.
    let max_channels = sqlx::query_scalar::<_, i32>(
        "SELECT max_channels FROM apps WHERE id = $1 FOR NO KEY UPDATE",
    )
    .bind(ch.app_id)
    .fetch_one(&mut *tx)
    .await?;
    let existing = sqlx::query_as::<_, ChannelRow>(
        "SELECT * FROM channels WHERE id = $1 AND app_id = $2 FOR UPDATE",
    )
    .bind(ch.id)
    .bind(ch.app_id)
    .fetch_optional(&mut *tx)
    .await?;
    let (row, created) = match existing {
        Some(row) if row.deleted_at.is_none() => (row, false),
        _ if count_channels(&mut *tx, ch.app_id).await? >= i64::from(max_channels) => {
            tx.rollback().await?;
            return Ok(None);
        }
        Some(_) => {
            let row = sqlx::query_as::<_, ChannelRow>(
                r#"UPDATE channels
                   SET name = $3, channel_type = $4, config = $5, max_participants = $6,
                       ad_hoc = true, deleted_at = NULL, updated_at = NOW(),
                       active_participants = (SELECT COUNT(*) FROM channel_memberships m
                                              WHERE m.channel_id = channels.id AND m.left_at IS NULL)
                   WHERE id = $1 AND app_id = $2
                   RETURNING *"#,
            )
            .bind(ch.id)
            .bind(ch.app_id)
            .bind(&ch.name)
            .bind(&ch.channel_type)
            .bind(&ch.config)
            .bind(ch.max_participants)
            .fetch_one(&mut *tx)
            .await?;
            (row, true)
        }
        None => {
            let row = sqlx::query_as::<_, ChannelRow>(
                r#"INSERT INTO channels (id, app_id, name, channel_type, config, max_participants, is_persistent, ad_hoc, active_participants, created_at, updated_at)
                   VALUES ($1, $2, $3, $4, $5, $6, false, true, 0, NOW(), NOW())
                   RETURNING *"#,
            )
            .bind(ch.id)
            .bind(ch.app_id)
            .bind(&ch.name)
            .bind(&ch.channel_type)
            .bind(&ch.config)
            .bind(ch.max_participants)
            .fetch_one(&mut *tx)
            .await?;
            (row, true)
        }
    };
    tx.commit().await?;
    Ok(Some((row, created)))
}

/// Soft-deletes an ad-hoc channel that has no active participants. Returns true when the row
/// was deleted by this call (so exactly one node announces `channel.destroyed`).
pub async fn delete_empty_ad_hoc_channel(
    pool: &DbPool,
    app_id: Uuid,
    channel_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let r = sqlx::query(
        r#"UPDATE channels SET deleted_at = NOW(), updated_at = NOW()
           WHERE app_id = $1 AND id = $2 AND ad_hoc AND deleted_at IS NULL
             AND active_participants <= 0
             AND NOT EXISTS (SELECT 1 FROM channel_memberships m WHERE m.channel_id = channels.id AND m.left_at IS NULL)"#,
    )
    .bind(app_id)
    .bind(channel_id)
    .execute(pool)
    .await?;
    Ok(r.rows_affected() > 0)
}

/// Undoes a soft delete of an ad-hoc channel that a participant entered concurrently (the
/// release saw an empty channel just before the join was persisted). Returns true when the row
/// was revived by this call.
pub async fn revive_ad_hoc_channel(
    pool: &DbPool,
    app_id: Uuid,
    channel_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let r = sqlx::query(
        r#"UPDATE channels SET deleted_at = NULL, updated_at = NOW()
           WHERE app_id = $1 AND id = $2 AND ad_hoc AND deleted_at IS NOT NULL"#,
    )
    .bind(app_id)
    .bind(channel_id)
    .execute(pool)
    .await?;
    Ok(r.rows_affected() > 0)
}

pub async fn get_channel(
    pool: &DbPool,
    app_id: Uuid,
    id: Uuid,
) -> Result<Option<ChannelRow>, sqlx::Error> {
    sqlx::query_as::<_, ChannelRow>(
        "SELECT * FROM channels WHERE app_id = $1 AND id = $2 AND deleted_at IS NULL",
    )
    .bind(app_id)
    .bind(id)
    .fetch_optional(pool)
    .await
}

/// Cross-tenant lookup for internal (non-API) use only, e.g. resolving a channel row from a
/// media-plane identifier. Callers MUST compare `app_id` before acting on the result.
pub async fn get_channel_any_app(
    pool: &DbPool,
    id: Uuid,
) -> Result<Option<ChannelRow>, sqlx::Error> {
    sqlx::query_as::<_, ChannelRow>("SELECT * FROM channels WHERE id = $1 AND deleted_at IS NULL")
        .bind(id)
        .fetch_optional(pool)
        .await
}

pub async fn list_channels(
    pool: &DbPool,
    app_id: Uuid,
    limit: i64,
    offset: i64,
) -> Result<Vec<ChannelRow>, sqlx::Error> {
    sqlx::query_as::<_, ChannelRow>(
        "SELECT * FROM channels WHERE app_id = $1 AND deleted_at IS NULL ORDER BY created_at DESC LIMIT $2 OFFSET $3"
    )
    .bind(app_id).bind(limit).bind(offset)
    .fetch_all(pool).await
}

pub async fn list_active_channels(
    pool: &DbPool,
    app_id: Uuid,
    limit: i64,
    offset: i64,
) -> Result<Vec<ChannelRow>, sqlx::Error> {
    sqlx::query_as::<_, ChannelRow>(
        "SELECT * FROM channels WHERE app_id = $1 AND deleted_at IS NULL AND active_participants > 0 ORDER BY active_participants DESC LIMIT $2 OFFSET $3"
    )
    .bind(app_id).bind(limit).bind(offset)
    .fetch_all(pool).await
}

/// Adjusts the live counter and returns the new value, so callers can detect the
/// `0 → 1` (activated) and `1 → 0` (deactivated) edges exactly once under the row lock.
pub async fn update_channel_participant_count(
    pool: &DbPool,
    channel_id: Uuid,
    delta: i32,
) -> Result<i32, sqlx::Error> {
    let count: Option<i32> = sqlx::query_scalar(
        "UPDATE channels SET active_participants = GREATEST(0, active_participants + $2), updated_at = NOW() WHERE id = $1 RETURNING active_participants",
    )
        .bind(channel_id).bind(delta)
        .fetch_optional(pool).await?;
    Ok(count.unwrap_or(0))
}

/// Re-derives `active_participants` from open memberships for the given channels; run after
/// stale memberships of a crashed node were closed so the counter does not drift.
/// Recomputes `active_participants` for `channel_ids` and returns `(app_id, channel_id)` of
/// the channels that ended up empty.
pub async fn recount_channel_participants(
    pool: &DbPool,
    channel_ids: &[Uuid],
) -> Result<Vec<(Uuid, Uuid)>, sqlx::Error> {
    if channel_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = sqlx::query_as::<_, (Uuid, Uuid, i32)>(
        r#"UPDATE channels c SET active_participants = (
               SELECT COUNT(*) FROM channel_memberships m JOIN sessions s ON s.id = m.session_id
           WHERE m.channel_id = c.id AND m.left_at IS NULL AND s.kind <> 'service'
           ), updated_at = NOW()
           WHERE c.id = ANY($1)
           RETURNING c.app_id, c.id, c.active_participants"#,
    )
    .bind(channel_ids)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .filter(|(_, _, n)| *n == 0)
        .map(|(app, id, _)| (app, id))
        .collect())
}

pub async fn delete_channel(
    pool: &DbPool,
    app_id: Uuid,
    channel_id: Uuid,
) -> Result<u64, sqlx::Error> {
    let r = sqlx::query("UPDATE channels SET deleted_at = NOW(), updated_at = NOW() WHERE app_id = $1 AND id = $2 AND deleted_at IS NULL")
        .bind(app_id).bind(channel_id).execute(pool).await?;
    Ok(r.rows_affected())
}

pub async fn update_channel_config(
    pool: &DbPool,
    app_id: Uuid,
    channel_id: Uuid,
    config: &serde_json::Value,
    max_participants: i32,
) -> Result<u64, sqlx::Error> {
    let r = sqlx::query("UPDATE channels SET config = $3, max_participants = $4, updated_at = NOW() WHERE app_id = $1 AND id = $2 AND deleted_at IS NULL")
        .bind(app_id).bind(channel_id).bind(config).bind(max_participants).execute(pool).await?;
    Ok(r.rows_affected())
}

pub async fn count_channels(
    db: impl sqlx::PgExecutor<'_>,
    app_id: Uuid,
) -> Result<i64, sqlx::Error> {
    let row: (i64,) =
        sqlx::query_as("SELECT COUNT(*) FROM channels WHERE app_id = $1 AND deleted_at IS NULL")
            .bind(app_id)
            .fetch_one(db)
            .await?;
    Ok(row.0)
}

pub async fn count_active_channels(pool: &DbPool, app_id: Uuid) -> Result<i64, sqlx::Error> {
    let row: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM channels WHERE app_id = $1 AND deleted_at IS NULL AND active_participants > 0")
        .bind(app_id).fetch_one(pool).await?;
    Ok(row.0)
}

// ── Session Queries ──

pub async fn create_session(pool: &DbPool, s: &SessionRow) -> Result<SessionRow, sqlx::Error> {
    sqlx::query_as::<_, SessionRow>(
        r#"INSERT INTO sessions (id, user_id, app_id, media_node_id, ip_address, user_agent, connected_at, kind)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING *"#
    )
    .bind(s.id).bind(s.user_id).bind(s.app_id).bind(s.media_node_id)
    .bind(&s.ip_address).bind(&s.user_agent).bind(s.connected_at).bind(&s.kind)
    .fetch_one(pool).await
}

/// Inserts the session unless the application already has `max_concurrent` open sessions
/// (`Ok(None)`). Count and insert run under a per-application transaction-scoped advisory
/// lock, so concurrent admissions on any node serialize and the limit holds fleet-wide.
/// Advisory-lock class for per-app session admission (`pg_advisory_xact_lock(class, app_key)`).
const SESSION_ADMISSION_LOCK_CLASS: i32 = 0x4155_5253; // "AURS"

pub async fn create_session_within_limit(
    pool: &DbPool,
    s: &SessionRow,
    max_concurrent: i64,
) -> Result<Option<SessionRow>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    // One transaction-scoped advisory lock per app serialises admission. The key is derived
    // in Rust from the app id so the lock does not depend on how the driver binds a UUID
    // parameter into a text cast.
    let b = s.app_id.as_bytes();
    let app_key =
        i32::from_le_bytes([b[0], b[1], b[2], b[3]]) ^ i32::from_le_bytes([b[4], b[5], b[6], b[7]]);
    sqlx::query("SELECT pg_advisory_xact_lock($1, $2)")
        .bind(SESSION_ADMISSION_LOCK_CLASS)
        .bind(app_key)
        .execute(&mut *tx)
        .await?;
    // A user reconnecting to the same node replaces their previous session there, which may
    // still be closing; it must not hold a slot against them.
    let (active,): (i64,) = sqlx::query_as(
        r#"SELECT COUNT(*) FROM sessions
           WHERE app_id = $1 AND disconnected_at IS NULL
             AND NOT (user_id = $2 AND media_node_id = $3)"#,
    )
    .bind(s.app_id)
    .bind(s.user_id)
    .bind(s.media_node_id)
    .fetch_one(&mut *tx)
    .await?;
    if active >= max_concurrent {
        tx.rollback().await?;
        return Ok(None);
    }
    let row = sqlx::query_as::<_, SessionRow>(
        r#"INSERT INTO sessions (id, user_id, app_id, media_node_id, ip_address, user_agent, connected_at, kind)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING *"#,
    )
    .bind(s.id)
    .bind(s.user_id)
    .bind(s.app_id)
    .bind(s.media_node_id)
    .bind(&s.ip_address)
    .bind(&s.user_agent)
    .bind(s.connected_at)
    .bind(&s.kind)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(Some(row))
}

pub async fn close_session(
    pool: &DbPool,
    session_id: Uuid,
    media_node_id: Uuid,
    reason: &str,
    quality: Option<serde_json::Value>,
) -> Result<u64, sqlx::Error> {
    let r = sqlx::query(
        r#"UPDATE sessions SET disconnected_at = NOW(), disconnect_reason = $3, quality_stats = $4
           WHERE id = $1 AND media_node_id = $2"#,
    )
    .bind(session_id)
    .bind(media_node_id)
    .bind(reason)
    .bind(quality)
    .execute(pool)
    .await?;
    Ok(r.rows_affected())
}

pub async fn get_session(
    pool: &DbPool,
    app_id: Uuid,
    id: Uuid,
) -> Result<Option<SessionRow>, sqlx::Error> {
    sqlx::query_as::<_, SessionRow>("SELECT * FROM sessions WHERE app_id = $1 AND id = $2")
        .bind(app_id)
        .bind(id)
        .fetch_optional(pool)
        .await
}

/// Close every session that is still marked open for a media node (used on node startup
/// so that a crash does not leave phantom active sessions).
/// Sessions and memberships a node left open are closed as of its last registry heartbeat
/// (never before they started), so the time between the node dying and the cleanup is not
/// billed as usage. A node with no registry row is closed as of now.
const STALE_CUTOFF_SQL: &str =
    "COALESCE((SELECT n.last_heartbeat FROM media_nodes n WHERE n.id = $1), NOW())";

pub async fn close_stale_sessions_for_node(
    pool: &DbPool,
    media_node_id: Uuid,
    reason: &str,
) -> Result<u64, sqlx::Error> {
    let r = sqlx::query(sqlx::AssertSqlSafe(format!(
        "UPDATE sessions SET disconnected_at = GREATEST(connected_at, LEAST(NOW(), {STALE_CUTOFF_SQL})), disconnect_reason = $2 \
         WHERE media_node_id = $1 AND disconnected_at IS NULL"
    )))
    .bind(media_node_id)
    .bind(reason)
    .execute(pool)
    .await?;
    Ok(r.rows_affected())
}

/// Media nodes that still own open sessions but have no registry row any more (pruned after
/// the 24 h retention, or never registered). Their sessions can only be closed as of now.
pub async fn orphaned_session_nodes(pool: &DbPool) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar::<_, Uuid>(
        r#"SELECT DISTINCT s.media_node_id FROM sessions s
           WHERE s.disconnected_at IS NULL
             AND NOT EXISTS (SELECT 1 FROM media_nodes n WHERE n.id = s.media_node_id)"#,
    )
    .fetch_all(pool)
    .await
}

/// Closes memberships left open by a previous crash of this node; returns the channel of every
/// closed membership so the participant counters can be recomputed.
pub async fn close_stale_memberships_for_node(
    pool: &DbPool,
    media_node_id: Uuid,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar::<_, Uuid>(sqlx::AssertSqlSafe(format!(
        "UPDATE channel_memberships SET left_at = GREATEST(joined_at, LEAST(NOW(), {STALE_CUTOFF_SQL})) \
         WHERE left_at IS NULL AND session_id IN (SELECT id FROM sessions WHERE media_node_id = $1) RETURNING channel_id"
    )))
    .bind(media_node_id)
    .fetch_all(pool)
    .await
}

/// Closes the open memberships of every session still marked live on a node that stopped
/// heartbeating, returning what was closed so the leave can be announced to the fleet.
/// Sessions a client already resumed elsewhere carry the new node id and are untouched.
pub async fn close_memberships_for_lost_node(
    pool: &DbPool,
    media_node_id: Uuid,
) -> Result<Vec<LostMembershipRow>, sqlx::Error> {
    sqlx::query_as::<_, LostMembershipRow>(sqlx::AssertSqlSafe(format!(
        r#"UPDATE channel_memberships m SET left_at = GREATEST(m.joined_at, LEAST(NOW(), {STALE_CUTOFF_SQL}))
           FROM sessions s, channels c
           WHERE s.id = m.session_id AND c.id = m.channel_id
             AND m.left_at IS NULL AND s.media_node_id = $1 AND s.disconnected_at IS NULL
           RETURNING c.app_id, m.channel_id, m.user_id, m.session_id, m.role"#,
    )))
    .bind(media_node_id)
    .fetch_all(pool)
    .await
}

/// Outcome of [`migrate_session`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MigratedSession {
    /// The session had been closed by node cleanup (`node_lost` / `node_restart`) and was
    /// reopened; its memberships were closed by that cleanup too and may be restored.
    pub reaped: bool,
    /// Channels whose membership rows are still open.
    pub open_channels: Vec<Uuid>,
    /// `sessions.quality_stats` as persisted by the previous node (running summary).
    pub quality_stats: Option<serde_json::Value>,
}

/// Moves a live session to another node (cross-node resume). Reopens a session the lost-node
/// reaper (or the node's own restart cleanup) already closed; a session closed for any other
/// reason (logout, kick, ban) is not resurrected. Returns `None` if the session does not exist
/// for this tenant/user or is not migratable.
pub async fn migrate_session(
    pool: &DbPool,
    session_id: Uuid,
    app_id: Uuid,
    user_id: Uuid,
    to_node: Uuid,
) -> Result<Option<MigratedSession>, sqlx::Error> {
    let previous = sqlx::query_as::<_, (Option<String>, Option<serde_json::Value>)>(
        r#"WITH before AS (
               SELECT id, disconnect_reason FROM sessions
               WHERE id = $1 AND app_id = $2 AND user_id = $3
                 AND (disconnected_at IS NULL OR disconnect_reason IN ('node_lost', 'node_restart'))
           )
           UPDATE sessions s SET media_node_id = $4, disconnected_at = NULL, disconnect_reason = NULL
           FROM before WHERE s.id = before.id
           RETURNING before.disconnect_reason, s.quality_stats"#,
    )
    .bind(session_id)
    .bind(app_id)
    .bind(user_id)
    .bind(to_node)
    .fetch_optional(pool)
    .await?;
    let Some((previous, quality_stats)) = previous else {
        return Ok(None);
    };
    let open = sqlx::query_scalar::<_, Uuid>(
        "SELECT channel_id FROM channel_memberships WHERE session_id = $1 AND left_at IS NULL",
    )
    .bind(session_id)
    .fetch_all(pool)
    .await?;
    Ok(Some(MigratedSession {
        reaped: previous.is_some(),
        open_channels: open,
        quality_stats,
    }))
}

/// Stores the running quality summary of a live session (periodic checkpoint so a session
/// lost with its node still has its quality history). Only the owning node may write it.
pub async fn update_session_quality(
    pool: &DbPool,
    session_id: Uuid,
    media_node_id: Uuid,
    quality: serde_json::Value,
) -> Result<u64, sqlx::Error> {
    let r = sqlx::query(
        "UPDATE sessions SET quality_stats = $3 WHERE id = $1 AND media_node_id = $2 AND disconnected_at IS NULL",
    )
    .bind(session_id)
    .bind(media_node_id)
    .bind(quality)
    .execute(pool)
    .await?;
    Ok(r.rows_affected())
}

/// Sessions of the application that started in `[from, to)`, worst average MOS first (ties: most
/// recent first). With `min_samples >= 1` only sessions rated at least that many times are
/// returned, so one bad first sample does not top the list. With `min_samples == 0` every session
/// of the range is returned and the unrated ones (bots, server-side participants, clients that
/// never reported) come after the rated ones, most recent first. Only summaries whose `samples`
/// and `mos_avg` are JSON numbers count as rated, so a hand-edited row cannot break the listing.
pub async fn worst_quality_sessions(
    pool: &DbPool,
    app_id: Uuid,
    from: DateTime<Utc>,
    to: DateTime<Utc>,
    min_samples: i64,
    limit: i64,
) -> Result<Vec<SessionRow>, sqlx::Error> {
    sqlx::query_as::<_, SessionRow>(
        r#"SELECT * FROM sessions
           WHERE app_id = $1 AND connected_at >= $2 AND connected_at < $3
             AND ($4 = 0 OR (
               jsonb_typeof(quality_stats->'mos_avg') = 'number'
               AND CASE WHEN jsonb_typeof(quality_stats->'samples') = 'number'
                        THEN (quality_stats->>'samples')::bigint ELSE -1 END >= $4))
           ORDER BY (jsonb_typeof(quality_stats->'mos_avg') = 'number') DESC,
                    (quality_stats->>'mos_avg')::double precision ASC NULLS LAST,
                    connected_at DESC
           LIMIT $5"#,
    )
    .bind(app_id)
    .bind(from)
    .bind(to)
    .bind(min_samples)
    .bind(limit)
    .fetch_all(pool)
    .await
}

pub async fn get_active_sessions_for_user(
    pool: &DbPool,
    user_id: Uuid,
) -> Result<Vec<SessionRow>, sqlx::Error> {
    sqlx::query_as::<_, SessionRow>(
        "SELECT * FROM sessions WHERE user_id = $1 AND disconnected_at IS NULL",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn count_active_sessions(pool: &DbPool, app_id: Uuid) -> Result<i64, sqlx::Error> {
    let row: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM sessions WHERE app_id = $1 AND disconnected_at IS NULL AND kind <> 'service'",
    )
    .bind(app_id)
    .fetch_one(pool)
    .await?;
    Ok(row.0)
}

// ── Channel Membership Queries ──

pub async fn add_channel_member(
    pool: &DbPool,
    m: &ChannelMembershipRow,
) -> Result<ChannelMembershipRow, sqlx::Error> {
    sqlx::query_as::<_, ChannelMembershipRow>(
        r#"INSERT INTO channel_memberships (id, channel_id, user_id, session_id, role, is_muted, is_server_muted, is_priority, waiting_to_speak, ssrc, joined_at)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11) RETURNING *"#
    )
    .bind(m.id).bind(m.channel_id).bind(m.user_id).bind(m.session_id)
    .bind(&m.role).bind(m.is_muted).bind(m.is_server_muted).bind(m.is_priority)
    .bind(m.waiting_to_speak).bind(m.ssrc).bind(m.joined_at)
    .fetch_one(pool).await
}

pub async fn remove_channel_member(
    pool: &DbPool,
    channel_id: Uuid,
    session_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE channel_memberships SET left_at = NOW() WHERE channel_id = $1 AND session_id = $2 AND left_at IS NULL")
        .bind(channel_id).bind(session_id)
        .execute(pool).await?;
    Ok(())
}

/// Close every open membership of `user_id` in a channel (kick). Tenant-checked via channels.
pub async fn remove_user_channel_memberships(
    pool: &DbPool,
    app_id: Uuid,
    channel_id: Uuid,
    user_id: Uuid,
) -> Result<u64, sqlx::Error> {
    let r = sqlx::query(
        r#"UPDATE channel_memberships m SET left_at = NOW()
           FROM channels c
           WHERE c.id = m.channel_id AND c.app_id = $1 AND m.channel_id = $2 AND m.user_id = $3 AND m.left_at IS NULL"#
    )
    .bind(app_id).bind(channel_id).bind(user_id)
    .execute(pool).await?;
    Ok(r.rows_affected())
}

pub async fn close_session_memberships(
    pool: &DbPool,
    session_id: Uuid,
    media_node_id: Uuid,
) -> Result<u64, sqlx::Error> {
    let r = sqlx::query(
        r#"UPDATE channel_memberships m SET left_at = NOW()
           FROM sessions s
           WHERE s.id = m.session_id AND m.session_id = $1 AND s.media_node_id = $2
             AND m.left_at IS NULL"#,
    )
    .bind(session_id)
    .bind(media_node_id)
    .execute(pool)
    .await?;
    Ok(r.rows_affected())
}

/// Active members of a channel, verified to belong to `app_id` via the channels table.
pub async fn get_channel_members(
    pool: &DbPool,
    app_id: Uuid,
    channel_id: Uuid,
) -> Result<Vec<ChannelMembershipRow>, sqlx::Error> {
    sqlx::query_as::<_, ChannelMembershipRow>(
        r#"SELECT m.* FROM channel_memberships m
           JOIN channels c ON c.id = m.channel_id
           WHERE c.app_id = $1 AND m.channel_id = $2 AND m.left_at IS NULL"#,
    )
    .bind(app_id)
    .bind(channel_id)
    .fetch_all(pool)
    .await
}

/// Active members of a channel with their display name and the node hosting their session
/// (for the roster a joining participant receives, including members on other nodes).
pub async fn get_channel_roster(
    pool: &DbPool,
    app_id: Uuid,
    channel_id: Uuid,
) -> Result<Vec<ChannelRosterRow>, sqlx::Error> {
    sqlx::query_as::<_, ChannelRosterRow>(
        r#"SELECT m.user_id, m.session_id, s.media_node_id, u.display_name, m.role,
                  m.is_muted, m.is_server_muted, m.is_priority, m.waiting_to_speak, m.ssrc
           FROM channel_memberships m
           JOIN channels c ON c.id = m.channel_id
           JOIN sessions s ON s.id = m.session_id
           JOIN users u ON u.id = m.user_id
           WHERE c.app_id = $1 AND m.channel_id = $2 AND m.left_at IS NULL
             AND s.disconnected_at IS NULL"#,
    )
    .bind(app_id)
    .bind(channel_id)
    .fetch_all(pool)
    .await
}

pub async fn set_server_mute(
    pool: &DbPool,
    app_id: Uuid,
    channel_id: Uuid,
    user_id: Uuid,
    muted: bool,
) -> Result<u64, sqlx::Error> {
    let r = sqlx::query(
        r#"UPDATE channel_memberships m SET is_server_muted = $4
           FROM channels c
           WHERE c.id = m.channel_id AND c.app_id = $1 AND m.channel_id = $2 AND m.user_id = $3 AND m.left_at IS NULL"#
    )
    .bind(app_id).bind(channel_id).bind(user_id).bind(muted)
    .execute(pool).await?;
    Ok(r.rows_affected())
}

/// Marks every open membership of `user_id` in the channel as (not) a priority speaker.
pub async fn set_membership_priority(
    pool: &DbPool,
    app_id: Uuid,
    channel_id: Uuid,
    user_id: Uuid,
    priority: bool,
) -> Result<u64, sqlx::Error> {
    let r = sqlx::query(
        r#"UPDATE channel_memberships m SET is_priority = $4
           FROM channels c
           WHERE c.id = m.channel_id AND c.app_id = $1 AND m.channel_id = $2 AND m.user_id = $3 AND m.left_at IS NULL"#
    )
    .bind(app_id).bind(channel_id).bind(user_id).bind(priority)
    .execute(pool).await?;
    Ok(r.rows_affected())
}

/// Marks the user's open memberships in the channel as holding (or waiting for) a speaker
/// slot.
pub async fn set_membership_waiting_to_speak(
    pool: &DbPool,
    app_id: Uuid,
    channel_id: Uuid,
    user_id: Uuid,
    waiting: bool,
) -> Result<u64, sqlx::Error> {
    let r = sqlx::query(
        r#"UPDATE channel_memberships m SET waiting_to_speak = $4
           FROM channels c
           WHERE c.id = m.channel_id AND c.app_id = $1 AND m.channel_id = $2 AND m.user_id = $3 AND m.left_at IS NULL"#
    )
    .bind(app_id).bind(channel_id).bind(user_id).bind(waiting)
    .execute(pool).await?;
    Ok(r.rows_affected())
}

pub async fn get_user_channels(
    pool: &DbPool,
    user_id: Uuid,
) -> Result<Vec<ChannelMembershipRow>, sqlx::Error> {
    sqlx::query_as::<_, ChannelMembershipRow>(
        "SELECT * FROM channel_memberships WHERE user_id = $1 AND left_at IS NULL",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

// ── User block (cross-mute) Queries ──

/// Adds a block; returns `false` if it already existed.
pub async fn add_user_block(
    pool: &DbPool,
    app_id: Uuid,
    user_id: Uuid,
    blocked_user_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let r = sqlx::query(
        "INSERT INTO user_blocks (app_id, user_id, blocked_user_id) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING",
    )
    .bind(app_id).bind(user_id).bind(blocked_user_id)
    .execute(pool).await?;
    Ok(r.rows_affected() > 0)
}

pub async fn remove_user_block(
    pool: &DbPool,
    app_id: Uuid,
    user_id: Uuid,
    blocked_user_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let r = sqlx::query(
        "DELETE FROM user_blocks WHERE app_id = $1 AND user_id = $2 AND blocked_user_id = $3",
    )
    .bind(app_id)
    .bind(user_id)
    .bind(blocked_user_id)
    .execute(pool)
    .await?;
    Ok(r.rows_affected() > 0)
}

/// Removes every block `user_id` placed; returns the users that were blocked.
pub async fn clear_user_blocks(
    pool: &DbPool,
    app_id: Uuid,
    user_id: Uuid,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar::<_, Uuid>(
        "DELETE FROM user_blocks WHERE app_id = $1 AND user_id = $2 RETURNING blocked_user_id",
    )
    .bind(app_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

/// Users blocked by `user_id`.
pub async fn list_user_blocks(
    pool: &DbPool,
    app_id: Uuid,
    user_id: Uuid,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar::<_, Uuid>(
        "SELECT blocked_user_id FROM user_blocks WHERE app_id = $1 AND user_id = $2 ORDER BY created_at",
    )
    .bind(app_id).bind(user_id)
    .fetch_all(pool).await
}

/// Users who blocked `user_id`.
pub async fn list_user_blocked_by(
    pool: &DbPool,
    app_id: Uuid,
    user_id: Uuid,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar::<_, Uuid>(
        "SELECT user_id FROM user_blocks WHERE app_id = $1 AND blocked_user_id = $2",
    )
    .bind(app_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn count_user_blocks(
    pool: &DbPool,
    app_id: Uuid,
    user_id: Uuid,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM user_blocks WHERE app_id = $1 AND user_id = $2",
    )
    .bind(app_id)
    .bind(user_id)
    .fetch_one(pool)
    .await
}

// ── Ban Queries ──

pub async fn create_ban(pool: &DbPool, ban: &BanRow) -> Result<BanRow, sqlx::Error> {
    sqlx::query_as::<_, BanRow>(
        r#"INSERT INTO bans (id, app_id, user_id, device_id, ip_address, scope, reason, issued_by, expires_at, created_at)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) RETURNING *"#
    )
    .bind(ban.id).bind(ban.app_id).bind(ban.user_id).bind(&ban.device_id)
    .bind(&ban.ip_address).bind(&ban.scope).bind(&ban.reason)
    .bind(ban.issued_by).bind(ban.expires_at).bind(ban.created_at)
    .fetch_one(pool).await
}

pub async fn get_active_bans_for_user(
    pool: &DbPool,
    app_id: Uuid,
    user_id: Uuid,
) -> Result<Vec<BanRow>, sqlx::Error> {
    sqlx::query_as::<_, BanRow>(
        "SELECT * FROM bans WHERE app_id = $1 AND user_id = $2 AND revoked_at IS NULL AND (expires_at IS NULL OR expires_at > NOW())"
    )
    .bind(app_id).bind(user_id).fetch_all(pool).await
}

/// Active bans that apply to a connection: the user's own bans plus `device`-scoped bans on
/// `device_id` and `ip_address`-scoped bans on `ip` issued against any other account of the app.
pub async fn get_active_bans_matching(
    pool: &DbPool,
    app_id: Uuid,
    user_id: Uuid,
    device_id: Option<&str>,
    ip: Option<&str>,
) -> Result<Vec<BanRow>, sqlx::Error> {
    sqlx::query_as::<_, BanRow>(
        "SELECT * FROM bans WHERE app_id = $1 AND revoked_at IS NULL AND (expires_at IS NULL OR expires_at > NOW()) \
         AND (user_id = $2 \
              OR (scope = 'device' AND device_id IS NOT NULL AND device_id = $3) \
              OR (scope = 'ip_address' AND ip_address IS NOT NULL AND ip_address = $4))",
    )
    .bind(app_id).bind(user_id).bind(device_id).bind(ip).fetch_all(pool).await
}

/// Address the user most recently connected from, if they ever had a session.
pub async fn latest_session_ip_for_user(
    pool: &DbPool,
    app_id: Uuid,
    user_id: Uuid,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar::<_, String>(
        "SELECT ip_address FROM sessions WHERE app_id = $1 AND user_id = $2 ORDER BY connected_at DESC LIMIT 1",
    )
    .bind(app_id).bind(user_id).fetch_optional(pool).await
}

/// Records `device_id` as the user's most recent device (`users.device_ids`, newest last,
/// bounded to the 16 most recent). A no-op when it already is the most recent one.
pub async fn remember_user_device(
    pool: &DbPool,
    app_id: Uuid,
    user_id: Uuid,
    device_id: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE users SET device_ids = ARRAY(\
             SELECT d FROM unnest(array_append(array_remove(device_ids, $3), $3)) WITH ORDINALITY AS t(d, n) \
             ORDER BY n OFFSET greatest(0, cardinality(array_append(array_remove(device_ids, $3), $3)) - 16)) \
         WHERE app_id = $1 AND id = $2 \
           AND (cardinality(device_ids) = 0 OR device_ids[cardinality(device_ids)] IS DISTINCT FROM $3)",
    )
    .bind(app_id).bind(user_id).bind(device_id).execute(pool).await?;
    Ok(())
}

pub async fn get_ban(
    pool: &DbPool,
    app_id: Uuid,
    ban_id: Uuid,
) -> Result<Option<BanRow>, sqlx::Error> {
    sqlx::query_as::<_, BanRow>("SELECT * FROM bans WHERE app_id = $1 AND id = $2")
        .bind(app_id)
        .bind(ban_id)
        .fetch_optional(pool)
        .await
}

pub async fn list_active_bans(
    pool: &DbPool,
    app_id: Uuid,
    limit: i64,
    offset: i64,
) -> Result<Vec<BanRow>, sqlx::Error> {
    sqlx::query_as::<_, BanRow>(
        "SELECT * FROM bans WHERE app_id = $1 AND revoked_at IS NULL AND (expires_at IS NULL OR expires_at > NOW()) ORDER BY created_at DESC LIMIT $2 OFFSET $3"
    )
    .bind(app_id).bind(limit).bind(offset).fetch_all(pool).await
}

pub async fn list_bans(
    pool: &DbPool,
    app_id: Uuid,
    user_id: Option<Uuid>,
    limit: i64,
    offset: i64,
) -> Result<Vec<BanRow>, sqlx::Error> {
    sqlx::query_as::<_, BanRow>(
        "SELECT * FROM bans WHERE app_id = $1 AND ($2::uuid IS NULL OR user_id = $2) ORDER BY created_at DESC LIMIT $3 OFFSET $4"
    )
    .bind(app_id).bind(user_id).bind(limit).bind(offset).fetch_all(pool).await
}

pub async fn revoke_ban(
    pool: &DbPool,
    app_id: Uuid,
    ban_id: Uuid,
    revoked_by: Uuid,
) -> Result<u64, sqlx::Error> {
    let r = sqlx::query("UPDATE bans SET revoked_at = NOW(), revoked_by = $3 WHERE app_id = $1 AND id = $2 AND revoked_at IS NULL")
        .bind(app_id).bind(ban_id).bind(revoked_by).execute(pool).await?;
    Ok(r.rows_affected())
}

// ── Moderation Event Queries ──

pub async fn create_moderation_event(
    pool: &DbPool,
    ev: &ModerationEventRow,
) -> Result<ModerationEventRow, sqlx::Error> {
    sqlx::query_as::<_, ModerationEventRow>(
        r#"INSERT INTO moderation_events (id, app_id, channel_id, target_user_id, reporter_user_id, moderator_user_id, event_type, reason, evidence, recording_id, status, created_at)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12) RETURNING *"#
    )
    .bind(ev.id).bind(ev.app_id).bind(ev.channel_id).bind(ev.target_user_id)
    .bind(ev.reporter_user_id).bind(ev.moderator_user_id)
    .bind(&ev.event_type).bind(&ev.reason).bind(&ev.evidence)
    .bind(ev.recording_id).bind(&ev.status).bind(ev.created_at)
    .fetch_one(pool).await
}

pub async fn list_moderation_events(
    pool: &DbPool,
    app_id: Uuid,
    status: Option<&str>,
    limit: i64,
    offset: i64,
) -> Result<Vec<ModerationEventRow>, sqlx::Error> {
    match status {
        Some(s) => {
            sqlx::query_as::<_, ModerationEventRow>(
                "SELECT * FROM moderation_events WHERE app_id = $1 AND status = $2 ORDER BY created_at DESC LIMIT $3 OFFSET $4"
            ).bind(app_id).bind(s).bind(limit).bind(offset).fetch_all(pool).await
        }
        None => {
            sqlx::query_as::<_, ModerationEventRow>(
                "SELECT * FROM moderation_events WHERE app_id = $1 ORDER BY created_at DESC LIMIT $2 OFFSET $3"
            ).bind(app_id).bind(limit).bind(offset).fetch_all(pool).await
        }
    }
}

/// Incidents raised by the safety pipeline (`event_type` `safety.voice` / `safety.text`),
/// newest first, optionally narrowed to one user, one source or one status.
pub async fn list_safety_incidents(
    pool: &DbPool,
    app_id: Uuid,
    user_id: Option<Uuid>,
    event_type: Option<&str>,
    status: Option<&str>,
    limit: i64,
    offset: i64,
) -> Result<Vec<ModerationEventRow>, sqlx::Error> {
    sqlx::query_as::<_, ModerationEventRow>(
        r#"SELECT * FROM moderation_events
           WHERE app_id = $1 AND event_type LIKE 'safety.%'
             AND ($2::uuid IS NULL OR target_user_id = $2)
             AND ($3::text IS NULL OR event_type = $3)
             AND ($4::text IS NULL OR status = $4)
           ORDER BY created_at DESC LIMIT $5 OFFSET $6"#,
    )
    .bind(app_id)
    .bind(user_id)
    .bind(event_type)
    .bind(status)
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await
}

/// `(score, created_at)` of the user's safety incidents since `since`, newest first, for
/// decayed risk scoring.
pub async fn list_safety_incident_scores(
    pool: &DbPool,
    app_id: Uuid,
    user_id: Uuid,
    since: DateTime<Utc>,
    limit: i64,
) -> Result<Vec<(f64, DateTime<Utc>)>, sqlx::Error> {
    sqlx::query_as::<_, (f64, DateTime<Utc>)>(
        r#"SELECT COALESCE((evidence->>'score')::float8, 0), created_at FROM moderation_events
           WHERE app_id = $1 AND target_user_id = $2 AND event_type LIKE 'safety.%'
             AND created_at > $3
           ORDER BY created_at DESC LIMIT $4"#,
    )
    .bind(app_id)
    .bind(user_id)
    .bind(since)
    .bind(limit)
    .fetch_all(pool)
    .await
}

/// Channels of `app_id` the user currently has an open membership in.
pub async fn get_user_channels_in_app(
    pool: &DbPool,
    app_id: Uuid,
    user_id: Uuid,
) -> Result<Vec<ChannelMembershipRow>, sqlx::Error> {
    sqlx::query_as::<_, ChannelMembershipRow>(
        r#"SELECT m.* FROM channel_memberships m
           JOIN channels c ON c.id = m.channel_id
           WHERE c.app_id = $1 AND m.user_id = $2 AND m.left_at IS NULL"#,
    )
    .bind(app_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn get_moderation_event(
    pool: &DbPool,
    app_id: Uuid,
    id: Uuid,
) -> Result<Option<ModerationEventRow>, sqlx::Error> {
    sqlx::query_as::<_, ModerationEventRow>(
        "SELECT * FROM moderation_events WHERE app_id = $1 AND id = $2",
    )
    .bind(app_id)
    .bind(id)
    .fetch_optional(pool)
    .await
}

pub async fn resolve_moderation_event(
    pool: &DbPool,
    app_id: Uuid,
    event_id: Uuid,
    moderator_id: Uuid,
    resolution: &str,
) -> Result<u64, sqlx::Error> {
    let r = sqlx::query("UPDATE moderation_events SET status = 'resolved', moderator_user_id = $3, resolution = $4, resolved_at = NOW() WHERE app_id = $1 AND id = $2 AND status <> 'resolved'")
        .bind(app_id).bind(event_id).bind(moderator_id).bind(resolution)
        .execute(pool).await?;
    Ok(r.rows_affected())
}

// ── Recording Queries ──

pub async fn create_recording(
    pool: &DbPool,
    rec: &RecordingRow,
) -> Result<RecordingRow, sqlx::Error> {
    sqlx::query_as::<_, RecordingRow>(
        r#"INSERT INTO recordings (id, app_id, channel_id, session_id, user_id, file_path, file_size_bytes, duration_secs, format, encrypted, encryption_key_id, started_at, ended_at, expires_at, created_at, kind, status, audio_started_at, sources, node_id, error)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19, $20, $21) RETURNING *"#
    )
    .bind(rec.id).bind(rec.app_id).bind(rec.channel_id).bind(rec.session_id)
    .bind(rec.user_id).bind(&rec.file_path).bind(rec.file_size_bytes)
    .bind(rec.duration_secs).bind(&rec.format).bind(rec.encrypted)
    .bind(&rec.encryption_key_id).bind(rec.started_at).bind(rec.ended_at).bind(rec.expires_at)
    .bind(rec.created_at).bind(&rec.kind).bind(&rec.status).bind(rec.audio_started_at)
    .bind(&rec.sources).bind(rec.node_id).bind(&rec.error)
    .fetch_one(pool).await
}

pub async fn get_recording(
    pool: &DbPool,
    app_id: Uuid,
    id: Uuid,
) -> Result<Option<RecordingRow>, sqlx::Error> {
    sqlx::query_as::<_, RecordingRow>("SELECT * FROM recordings WHERE app_id = $1 AND id = $2")
        .bind(app_id)
        .bind(id)
        .fetch_optional(pool)
        .await
}

/// Tenant-scoped lookup of several recordings at once (missing ids are simply absent).
pub async fn get_recordings(
    pool: &DbPool,
    app_id: Uuid,
    ids: &[Uuid],
) -> Result<Vec<RecordingRow>, sqlx::Error> {
    sqlx::query_as::<_, RecordingRow>(
        "SELECT * FROM recordings WHERE app_id = $1 AND id = ANY($2) ORDER BY started_at",
    )
    .bind(app_id)
    .bind(ids)
    .fetch_all(pool)
    .await
}

/// Finished tracks of a channel (captures only, never evidence clips or other mixdowns).
pub async fn list_channel_tracks(
    pool: &DbPool,
    app_id: Uuid,
    channel_id: Uuid,
    limit: i64,
) -> Result<Vec<RecordingRow>, sqlx::Error> {
    sqlx::query_as::<_, RecordingRow>(
        "SELECT * FROM recordings WHERE app_id = $1 AND channel_id = $2 AND kind = 'recording' AND status = 'ready' ORDER BY started_at LIMIT $3",
    )
    .bind(app_id).bind(channel_id).bind(limit)
    .fetch_all(pool).await
}

/// Mixdowns rendered from any of the given tracks.
pub async fn list_recordings_derived_from(
    pool: &DbPool,
    app_id: Uuid,
    source_ids: &[Uuid],
) -> Result<Vec<RecordingRow>, sqlx::Error> {
    sqlx::query_as::<_, RecordingRow>(
        "SELECT * FROM recordings WHERE app_id = $1 AND sources && $2",
    )
    .bind(app_id)
    .bind(source_ids)
    .fetch_all(pool)
    .await
}

/// Mixdowns a node was rendering when it stopped (found at startup).
pub async fn list_processing_recordings_on_node(
    pool: &DbPool,
    node_id: Uuid,
) -> Result<Vec<RecordingRow>, sqlx::Error> {
    sqlx::query_as::<_, RecordingRow>(
        "SELECT * FROM recordings WHERE node_id = $1 AND status = 'processing'",
    )
    .bind(node_id)
    .fetch_all(pool)
    .await
}

pub async fn list_recordings(
    pool: &DbPool,
    app_id: Uuid,
    channel_id: Option<Uuid>,
    limit: i64,
    offset: i64,
) -> Result<Vec<RecordingRow>, sqlx::Error> {
    sqlx::query_as::<_, RecordingRow>(
        "SELECT * FROM recordings WHERE app_id = $1 AND ($2::uuid IS NULL OR channel_id = $2) ORDER BY started_at DESC LIMIT $3 OFFSET $4"
    )
    .bind(app_id).bind(channel_id).bind(limit).bind(offset).fetch_all(pool).await
}

/// Returns `false` when the row no longer exists (erased while the recording was live).
pub async fn finish_recording(
    pool: &DbPool,
    id: Uuid,
    size: i64,
    duration: f64,
    audio_started_at: Option<DateTime<Utc>>,
) -> Result<bool, sqlx::Error> {
    let r = sqlx::query("UPDATE recordings SET ended_at = NOW(), status = 'ready', error = NULL, file_size_bytes = $2, duration_secs = $3, audio_started_at = $4 WHERE id = $1")
        .bind(id).bind(size).bind(duration).bind(audio_started_at).execute(pool).await?;
    Ok(r.rows_affected() > 0)
}

/// Marks a mixdown as failed; returns `false` when the row was deleted meanwhile.
pub async fn fail_recording(pool: &DbPool, id: Uuid, error: &str) -> Result<bool, sqlx::Error> {
    let r = sqlx::query("UPDATE recordings SET ended_at = NOW(), status = 'failed', error = $2 WHERE id = $1 AND status = 'processing'")
        .bind(id).bind(error).execute(pool).await?;
    Ok(r.rows_affected() > 0)
}

pub async fn delete_expired_recordings(pool: &DbPool) -> Result<u64, sqlx::Error> {
    let result = sqlx::query("DELETE FROM recordings WHERE expires_at < NOW()")
        .execute(pool)
        .await?;
    Ok(result.rows_affected())
}

pub async fn list_expired_recordings(
    pool: &DbPool,
    limit: i64,
) -> Result<Vec<RecordingRow>, sqlx::Error> {
    sqlx::query_as::<_, RecordingRow>("SELECT * FROM recordings WHERE expires_at < NOW() LIMIT $1")
        .bind(limit)
        .fetch_all(pool)
        .await
}

pub async fn delete_recording(pool: &DbPool, id: uuid::Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM recordings WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

// ── Recording transcripts ──

/// Creates or resets a transcript request (`queued`); returns `false` when the recording is
/// unknown for that tenant or a transcript job is still running for it.
pub async fn queue_recording_transcript(
    pool: &DbPool,
    app_id: Uuid,
    recording_id: Uuid,
    node_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let r = sqlx::query(
        r#"INSERT INTO recording_transcripts (recording_id, app_id, status, node_id, requested_at)
           SELECT id, app_id, 'queued', $3, NOW() FROM recordings WHERE app_id = $1 AND id = $2
           ON CONFLICT (recording_id) DO UPDATE
             SET status = 'queued', node_id = EXCLUDED.node_id, requested_at = NOW(), error = NULL,
                 text = '', segments = '[]'::jsonb, duration_ms = 0, finished_at = NULL,
                 provider = NULL, language = NULL
             WHERE recording_transcripts.status NOT IN ('queued', 'running')"#,
    )
    .bind(app_id)
    .bind(recording_id)
    .bind(node_id)
    .execute(pool)
    .await?;
    Ok(r.rows_affected() > 0)
}

pub async fn get_recording_transcript(
    pool: &DbPool,
    app_id: Uuid,
    recording_id: Uuid,
) -> Result<Option<RecordingTranscriptRow>, sqlx::Error> {
    sqlx::query_as::<_, RecordingTranscriptRow>(
        "SELECT * FROM recording_transcripts WHERE app_id = $1 AND recording_id = $2",
    )
    .bind(app_id)
    .bind(recording_id)
    .fetch_optional(pool)
    .await
}

/// Transcript jobs a node accepted but did not finish (found at startup).
pub async fn list_unfinished_transcripts_on_node(
    pool: &DbPool,
    node_id: Uuid,
) -> Result<Vec<RecordingTranscriptRow>, sqlx::Error> {
    sqlx::query_as::<_, RecordingTranscriptRow>(
        "SELECT * FROM recording_transcripts WHERE node_id = $1 AND status IN ('queued', 'running')",
    )
    .bind(node_id)
    .fetch_all(pool)
    .await
}

/// `queued` → `running`; returns `false` when the request was withdrawn or taken over.
pub async fn start_recording_transcript(
    pool: &DbPool,
    recording_id: Uuid,
    node_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let r = sqlx::query(
        "UPDATE recording_transcripts SET status = 'running' WHERE recording_id = $1 AND node_id = $2 AND status = 'queued'",
    )
    .bind(recording_id)
    .bind(node_id)
    .execute(pool)
    .await?;
    Ok(r.rows_affected() > 0)
}

#[allow(clippy::too_many_arguments)]
pub async fn complete_recording_transcript(
    pool: &DbPool,
    recording_id: Uuid,
    node_id: Uuid,
    provider: &str,
    language: Option<&str>,
    text: &str,
    segments: &serde_json::Value,
    duration_ms: i64,
) -> Result<bool, sqlx::Error> {
    let r = sqlx::query(
        r#"UPDATE recording_transcripts
           SET status = 'ready', provider = $3, language = $4, text = $5, segments = $6,
               duration_ms = $7, error = NULL, finished_at = NOW()
           WHERE recording_id = $1 AND node_id = $2 AND status = 'running'"#,
    )
    .bind(recording_id)
    .bind(node_id)
    .bind(provider)
    .bind(language)
    .bind(text)
    .bind(segments)
    .bind(duration_ms)
    .execute(pool)
    .await?;
    Ok(r.rows_affected() > 0)
}

pub async fn fail_recording_transcript(
    pool: &DbPool,
    recording_id: Uuid,
    node_id: Uuid,
    error: &str,
) -> Result<bool, sqlx::Error> {
    let r = sqlx::query(
        "UPDATE recording_transcripts SET status = 'failed', error = $3, finished_at = NOW() WHERE recording_id = $1 AND node_id = $2 AND status IN ('queued', 'running')",
    )
    .bind(recording_id)
    .bind(node_id)
    .bind(error)
    .execute(pool)
    .await?;
    Ok(r.rows_affected() > 0)
}

// ── Chat Queries ──

pub async fn insert_chat_message(pool: &DbPool, m: &ChatMessageRow) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"INSERT INTO chat_messages (id, app_id, channel_id, from_user_id, display_name, to_user_id, text, metadata, sent_at, offline)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)"#,
    )
    .bind(m.id).bind(m.app_id).bind(m.channel_id).bind(m.from_user_id)
    .bind(&m.display_name).bind(m.to_user_id).bind(&m.text).bind(&m.metadata)
    .bind(m.sent_at).bind(m.offline)
    .execute(pool).await?;
    Ok(())
}

/// Keyset order of a history page: newest first, or oldest first when paging forward from
/// `after` (`forward`), so the page is always contiguous with its anchor cursor.
fn page_order(forward: bool) -> &'static str {
    if forward {
        "sent_at ASC, id ASC"
    } else {
        "sent_at DESC, id DESC"
    }
}

/// Page of a channel's messages strictly between the cursors (`before` = older than, `after`
/// = newer than), ordered by `(sent_at, id)` so pages never skip or repeat.
pub async fn list_channel_messages(
    pool: &DbPool,
    app_id: Uuid,
    channel_id: Uuid,
    before: Option<MessageCursor>,
    after: Option<MessageCursor>,
    forward: bool,
    limit: i64,
) -> Result<Vec<ChatMessageRow>, sqlx::Error> {
    sqlx::query_as::<_, ChatMessageRow>(sqlx::AssertSqlSafe(format!(
        r#"SELECT * FROM chat_messages
           WHERE app_id = $1 AND channel_id = $2
             AND ($3::timestamptz IS NULL OR (sent_at, id) < ($3, $4::uuid))
             AND ($5::timestamptz IS NULL OR (sent_at, id) > ($5, $6::uuid))
           ORDER BY {} LIMIT $7"#,
        page_order(forward)
    )))
    .bind(app_id)
    .bind(channel_id)
    .bind(before.map(|c| c.sent_at))
    .bind(before.map(|c| c.id))
    .bind(after.map(|c| c.sent_at))
    .bind(after.map(|c| c.id))
    .bind(limit)
    .fetch_all(pool)
    .await
}

/// Newest-first page of the directed messages exchanged between two users (both directions).
#[allow(clippy::too_many_arguments)]
pub async fn list_direct_messages(
    pool: &DbPool,
    app_id: Uuid,
    user_id: Uuid,
    peer_id: Uuid,
    before: Option<MessageCursor>,
    after: Option<MessageCursor>,
    forward: bool,
    limit: i64,
) -> Result<Vec<ChatMessageRow>, sqlx::Error> {
    sqlx::query_as::<_, ChatMessageRow>(sqlx::AssertSqlSafe(format!(
        r#"SELECT * FROM chat_messages
           WHERE app_id = $1
             AND ((from_user_id = $2 AND to_user_id = $3) OR (from_user_id = $3 AND to_user_id = $2))
             AND ($4::timestamptz IS NULL OR (sent_at, id) < ($4, $5::uuid))
             AND ($6::timestamptz IS NULL OR (sent_at, id) > ($6, $7::uuid))
           ORDER BY {} LIMIT $8"#,
        page_order(forward)
    )))
    .bind(app_id)
    .bind(user_id)
    .bind(peer_id)
    .bind(before.map(|c| c.sent_at))
    .bind(before.map(|c| c.id))
    .bind(after.map(|c| c.sent_at))
    .bind(after.map(|c| c.id))
    .bind(limit)
    .fetch_all(pool)
    .await
}

/// Newest-first page of everything a user sent or was sent directly (moderation evidence,
/// data export).
pub async fn list_user_messages(
    pool: &DbPool,
    app_id: Uuid,
    user_id: Uuid,
    before: Option<MessageCursor>,
    after: Option<MessageCursor>,
    forward: bool,
    limit: i64,
) -> Result<Vec<ChatMessageRow>, sqlx::Error> {
    sqlx::query_as::<_, ChatMessageRow>(sqlx::AssertSqlSafe(format!(
        r#"SELECT * FROM chat_messages
           WHERE app_id = $1 AND (from_user_id = $2 OR to_user_id = $2)
             AND ($3::timestamptz IS NULL OR (sent_at, id) < ($3, $4::uuid))
             AND ($5::timestamptz IS NULL OR (sent_at, id) > ($5, $6::uuid))
           ORDER BY {} LIMIT $7"#,
        page_order(forward)
    )))
    .bind(app_id)
    .bind(user_id)
    .bind(before.map(|c| c.sent_at))
    .bind(before.map(|c| c.id))
    .bind(after.map(|c| c.sent_at))
    .bind(after.map(|c| c.id))
    .bind(limit)
    .fetch_all(pool)
    .await
}

pub async fn get_chat_message(
    pool: &DbPool,
    app_id: Uuid,
    id: Uuid,
) -> Result<Option<ChatMessageRow>, sqlx::Error> {
    sqlx::query_as::<_, ChatMessageRow>("SELECT * FROM chat_messages WHERE app_id = $1 AND id = $2")
        .bind(app_id)
        .bind(id)
        .fetch_optional(pool)
        .await
}

/// Replaces text/metadata of a live (not deleted) message; `None` when there is no such
/// message in the app.
pub async fn update_chat_message_text(
    pool: &DbPool,
    app_id: Uuid,
    id: Uuid,
    text: &str,
    metadata: &Option<serde_json::Value>,
) -> Result<Option<ChatMessageRow>, sqlx::Error> {
    sqlx::query_as::<_, ChatMessageRow>(
        r#"UPDATE chat_messages SET text = $3, metadata = $4, edited_at = NOW()
           WHERE app_id = $1 AND id = $2 AND deleted_at IS NULL
           RETURNING *"#,
    )
    .bind(app_id)
    .bind(id)
    .bind(text)
    .bind(metadata)
    .fetch_optional(pool)
    .await
}

/// Turns a live message into a tombstone (empty text, no metadata, no reactions); `None`
/// when there is no live message with that id in the app.
pub async fn delete_chat_message(
    pool: &DbPool,
    app_id: Uuid,
    id: Uuid,
    deleted_by: Uuid,
) -> Result<Option<ChatMessageRow>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let row = sqlx::query_as::<_, ChatMessageRow>(
        r#"UPDATE chat_messages
           SET text = '', metadata = NULL, deleted_at = NOW(), deleted_by = $3
           WHERE app_id = $1 AND id = $2 AND deleted_at IS NULL
           RETURNING *"#,
    )
    .bind(app_id)
    .bind(id)
    .bind(deleted_by)
    .fetch_optional(&mut *tx)
    .await?;
    if row.is_some() {
        sqlx::query("DELETE FROM chat_reactions WHERE app_id = $1 AND message_id = $2")
            .bind(app_id)
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(row)
}

// ── Chat reactions ──

/// Adds `reaction` by `user_id` unless the message already carries `max_distinct` other
/// reactions; idempotent for a repeated (user, reaction).
pub async fn add_chat_reaction(
    pool: &DbPool,
    app_id: Uuid,
    message_id: Uuid,
    user_id: Uuid,
    reaction: &str,
    max_distinct: i64,
) -> Result<ReactionAdd, sqlx::Error> {
    let (others,): (i64,) = sqlx::query_as(
        r#"SELECT COUNT(DISTINCT reaction) FROM chat_reactions
           WHERE app_id = $1 AND message_id = $2 AND reaction <> $3"#,
    )
    .bind(app_id)
    .bind(message_id)
    .bind(reaction)
    .fetch_one(pool)
    .await?;
    if others >= max_distinct {
        let (exists,): (bool,) = sqlx::query_as(
            r#"SELECT EXISTS(SELECT 1 FROM chat_reactions
                             WHERE app_id = $1 AND message_id = $2 AND reaction = $3)"#,
        )
        .bind(app_id)
        .bind(message_id)
        .bind(reaction)
        .fetch_one(pool)
        .await?;
        if !exists {
            return Ok(ReactionAdd::TooManyDistinct);
        }
    }
    let r = sqlx::query(
        r#"INSERT INTO chat_reactions (app_id, message_id, user_id, reaction)
           VALUES ($1, $2, $3, $4) ON CONFLICT DO NOTHING"#,
    )
    .bind(app_id)
    .bind(message_id)
    .bind(user_id)
    .bind(reaction)
    .execute(pool)
    .await?;
    Ok(if r.rows_affected() > 0 {
        ReactionAdd::Added
    } else {
        ReactionAdd::AlreadySet
    })
}

/// Removes `user_id`'s `reaction`; `false` when it was not set.
pub async fn remove_chat_reaction(
    pool: &DbPool,
    app_id: Uuid,
    message_id: Uuid,
    user_id: Uuid,
    reaction: &str,
) -> Result<bool, sqlx::Error> {
    let r = sqlx::query(
        r#"DELETE FROM chat_reactions
           WHERE app_id = $1 AND message_id = $2 AND user_id = $3 AND reaction = $4"#,
    )
    .bind(app_id)
    .bind(message_id)
    .bind(user_id)
    .bind(reaction)
    .execute(pool)
    .await?;
    Ok(r.rows_affected() > 0)
}

/// Users currently carrying `reaction` on the message.
pub async fn count_chat_reaction(
    pool: &DbPool,
    app_id: Uuid,
    message_id: Uuid,
    reaction: &str,
) -> Result<i64, sqlx::Error> {
    let (n,): (i64,) = sqlx::query_as(
        r#"SELECT COUNT(*) FROM chat_reactions
           WHERE app_id = $1 AND message_id = $2 AND reaction = $3"#,
    )
    .bind(app_id)
    .bind(message_id)
    .bind(reaction)
    .fetch_one(pool)
    .await?;
    Ok(n)
}

/// Reaction tallies of a page of messages, most-used first per message. `user_ids` is cut
/// at `shown` reactors, the `reader` (when they reacted) always first.
pub async fn list_chat_reactions(
    pool: &DbPool,
    app_id: Uuid,
    message_ids: &[Uuid],
    reader: Option<Uuid>,
    shown: i64,
) -> Result<Vec<ChatReactionRow>, sqlx::Error> {
    if message_ids.is_empty() {
        return Ok(Vec::new());
    }
    sqlx::query_as::<_, ChatReactionRow>(
        r#"SELECT message_id, reaction, COUNT(*) AS count,
                  (ARRAY_AGG(user_id ORDER BY COALESCE(user_id = $3::uuid, false) DESC, reacted_at ASC, user_id ASC))[1:$4] AS user_ids
           FROM chat_reactions
           WHERE app_id = $1 AND message_id = ANY($2)
           GROUP BY message_id, reaction
           ORDER BY message_id, count DESC, MIN(reacted_at) ASC, reaction ASC"#,
    )
    .bind(app_id)
    .bind(message_ids)
    .bind(reader)
    .bind(shown as i32)
    .fetch_all(pool)
    .await
}

// ── Chat search ──

/// Newest-first page of live messages of `scope` matching the web-search style `query`
/// (`websearch_to_tsquery('simple', …)`: words are AND-ed, `"quoted phrases"`, `-excluded`,
/// `or`). `None` when the query has no searchable term.
pub async fn search_chat_messages(
    pool: &DbPool,
    app_id: Uuid,
    scope: ChatSearchScope,
    query: &str,
    from_user_id: Option<Uuid>,
    before: Option<MessageCursor>,
    limit: i64,
) -> Result<Option<Vec<ChatMessageRow>>, sqlx::Error> {
    let (has_terms,): (bool,) =
        sqlx::query_as("SELECT numnode(websearch_to_tsquery('simple', $1)) > 0")
            .bind(query)
            .fetch_one(pool)
            .await?;
    if !has_terms {
        return Ok(None);
    }
    let (channel_id, user_a, user_b) = match scope {
        ChatSearchScope::Channel(c) => (Some(c), None, None),
        ChatSearchScope::Direct(a, b) => (None, Some(a), Some(b)),
        ChatSearchScope::User(u) => (None, Some(u), None),
    };
    let rows = sqlx::query_as::<_, ChatMessageRow>(
        r#"SELECT * FROM chat_messages
           WHERE app_id = $1 AND deleted_at IS NULL
             AND text_search @@ websearch_to_tsquery('simple', $2)
             AND (($3::uuid IS NOT NULL AND channel_id = $3)
                  OR ($3::uuid IS NULL AND $5::uuid IS NOT NULL
                      AND ((from_user_id = $4 AND to_user_id = $5) OR (from_user_id = $5 AND to_user_id = $4)))
                  OR ($3::uuid IS NULL AND $5::uuid IS NULL AND to_user_id IS NOT NULL
                      AND (from_user_id = $4 OR to_user_id = $4)))
             AND ($6::uuid IS NULL OR from_user_id = $6)
             AND ($7::timestamptz IS NULL OR (sent_at, id) < ($7, $8::uuid))
           ORDER BY sent_at DESC, id DESC LIMIT $9"#,
    )
    .bind(app_id)
    .bind(query)
    .bind(channel_id)
    .bind(user_a)
    .bind(user_b)
    .bind(from_user_id)
    .bind(before.map(|c| c.sent_at))
    .bind(before.map(|c| c.id))
    .bind(limit)
    .fetch_all(pool)
    .await?;
    Ok(Some(rows))
}

/// Number of messages in a conversation newer than `after` that `user_id` did not send, capped
/// at `cap` so a long-idle member cannot trigger a full scan.
pub async fn count_unread_messages(
    pool: &DbPool,
    app_id: Uuid,
    user_id: Uuid,
    conversation: ChatConversation,
    after: Option<MessageCursor>,
    cap: i64,
) -> Result<i64, sqlx::Error> {
    let (channel_id, peer_id) = match conversation {
        ChatConversation::Channel(c) => (Some(c), None),
        ChatConversation::Direct(p) => (None, Some(p)),
    };
    let (n,): (i64,) = sqlx::query_as(
        r#"SELECT COUNT(*) FROM (
             SELECT 1 FROM chat_messages
             WHERE app_id = $1
               AND from_user_id <> $2
               AND deleted_at IS NULL
               AND (($3::uuid IS NOT NULL AND channel_id = $3)
                    OR ($4::uuid IS NOT NULL AND to_user_id = $2 AND from_user_id = $4))
               AND ($5::timestamptz IS NULL OR (sent_at, id) > ($5, $6::uuid))
             LIMIT $7
           ) unread"#,
    )
    .bind(app_id)
    .bind(user_id)
    .bind(channel_id)
    .bind(peer_id)
    .bind(after.map(|c| c.sent_at))
    .bind(after.map(|c| c.id))
    .bind(cap)
    .fetch_one(pool)
    .await?;
    Ok(n)
}

// ── Chat inbox (offline delivery of directed messages) ──

/// Oldest-first directed messages to `user_id` that were accepted while the user was offline
/// and are newer than the user's read marker for the sender (or unread entirely), not older
/// than `min_sent_at`. The newest `limit` of them: the client pages further back via history.
pub async fn list_unread_offline_messages(
    pool: &DbPool,
    app_id: Uuid,
    user_id: Uuid,
    min_sent_at: Option<DateTime<Utc>>,
    limit: i64,
) -> Result<Vec<ChatMessageRow>, sqlx::Error> {
    sqlx::query_as::<_, ChatMessageRow>(
        r#"SELECT m.* FROM (
             SELECT m.* FROM chat_messages m
             LEFT JOIN chat_read_markers rm
               ON rm.app_id = m.app_id AND rm.user_id = m.to_user_id
              AND rm.kind = 'direct' AND rm.conversation_id = m.from_user_id
             WHERE m.app_id = $1 AND m.to_user_id = $2 AND m.offline
               AND m.deleted_at IS NULL
               AND ($3::timestamptz IS NULL OR m.sent_at >= $3)
               AND (rm.message_id IS NULL
                    OR (m.sent_at, m.id) > (rm.message_sent_at, rm.message_id))
             ORDER BY m.sent_at DESC, m.id DESC LIMIT $4
           ) m ORDER BY m.sent_at ASC, m.id ASC"#,
    )
    .bind(app_id)
    .bind(user_id)
    .bind(min_sent_at)
    .bind(limit)
    .fetch_all(pool)
    .await
}

// ── Chat read markers ──

/// Advances `user_id`'s read marker in `conversation` to `message`; returns the stored marker
/// when it moved (`None` when the message is not newer than the current marker).
pub async fn advance_read_marker(
    pool: &DbPool,
    app_id: Uuid,
    user_id: Uuid,
    conversation: ChatConversation,
    message: MessageCursor,
) -> Result<Option<ChatReadMarkerRow>, sqlx::Error> {
    sqlx::query_as::<_, ChatReadMarkerRow>(
        r#"INSERT INTO chat_read_markers
             (app_id, user_id, kind, conversation_id, message_id, message_sent_at, read_at)
           VALUES ($1, $2, $3, $4, $5, $6, NOW())
           ON CONFLICT (app_id, user_id, kind, conversation_id) DO UPDATE
             SET message_id = EXCLUDED.message_id, message_sent_at = EXCLUDED.message_sent_at,
                 read_at = NOW()
             WHERE (chat_read_markers.message_sent_at, chat_read_markers.message_id)
                   < (EXCLUDED.message_sent_at, EXCLUDED.message_id)
           RETURNING *"#,
    )
    .bind(app_id)
    .bind(user_id)
    .bind(conversation.kind())
    .bind(conversation.id())
    .bind(message.id)
    .bind(message.sent_at)
    .fetch_optional(pool)
    .await
}

pub async fn get_read_marker(
    pool: &DbPool,
    app_id: Uuid,
    user_id: Uuid,
    conversation: ChatConversation,
) -> Result<Option<ChatReadMarkerRow>, sqlx::Error> {
    sqlx::query_as::<_, ChatReadMarkerRow>(
        r#"SELECT * FROM chat_read_markers
           WHERE app_id = $1 AND user_id = $2 AND kind = $3 AND conversation_id = $4"#,
    )
    .bind(app_id)
    .bind(user_id)
    .bind(conversation.kind())
    .bind(conversation.id())
    .fetch_optional(pool)
    .await
}

/// Read markers of the given users in a channel.
pub async fn list_channel_read_markers(
    pool: &DbPool,
    app_id: Uuid,
    channel_id: Uuid,
    user_ids: Option<&[Uuid]>,
    limit: i64,
) -> Result<Vec<ChatReadMarkerRow>, sqlx::Error> {
    sqlx::query_as::<_, ChatReadMarkerRow>(
        r#"SELECT * FROM chat_read_markers
           WHERE app_id = $1 AND kind = 'channel' AND conversation_id = $2
             AND ($3::uuid[] IS NULL OR user_id = ANY($3))
           ORDER BY read_at DESC LIMIT $4"#,
    )
    .bind(app_id)
    .bind(channel_id)
    .bind(user_ids)
    .bind(limit)
    .fetch_all(pool)
    .await
}

/// Every read marker of a user (support tooling, data export).
pub async fn list_user_read_markers(
    pool: &DbPool,
    app_id: Uuid,
    user_id: Uuid,
    limit: i64,
) -> Result<Vec<ChatReadMarkerRow>, sqlx::Error> {
    sqlx::query_as::<_, ChatReadMarkerRow>(
        r#"SELECT * FROM chat_read_markers WHERE app_id = $1 AND user_id = $2
           ORDER BY read_at DESC LIMIT $3"#,
    )
    .bind(app_id)
    .bind(user_id)
    .bind(limit)
    .fetch_all(pool)
    .await
}

pub async fn delete_chat_messages_before(
    pool: &DbPool,
    cutoff: DateTime<Utc>,
) -> Result<u64, sqlx::Error> {
    let r = sqlx::query("DELETE FROM chat_messages WHERE sent_at < $1")
        .bind(cutoff)
        .execute(pool)
        .await?;
    Ok(r.rows_affected())
}

// ── Chat device cursors ──

/// Directed messages to `user_id` newer than `after` (all of them when `None`) that are not
/// deleted and, if set, not older than `min_sent_at`: the newest `limit`, returned oldest
/// first. Read markers play no part — this is a device's own delivery queue.
pub async fn list_direct_messages_after(
    pool: &DbPool,
    app_id: Uuid,
    user_id: Uuid,
    after: Option<MessageCursor>,
    min_sent_at: Option<DateTime<Utc>>,
    limit: i64,
) -> Result<Vec<ChatMessageRow>, sqlx::Error> {
    sqlx::query_as::<_, ChatMessageRow>(
        r#"SELECT m.* FROM (
             SELECT m.* FROM chat_messages m
             WHERE m.app_id = $1 AND m.to_user_id = $2 AND m.deleted_at IS NULL
               AND ($3::timestamptz IS NULL OR (m.sent_at, m.id) > ($3, $4::uuid))
               AND ($5::timestamptz IS NULL OR m.sent_at >= $5)
             ORDER BY m.sent_at DESC, m.id DESC LIMIT $6
           ) m ORDER BY m.sent_at ASC, m.id ASC"#,
    )
    .bind(app_id)
    .bind(user_id)
    .bind(after.map(|c| c.sent_at))
    .bind(after.map(|c| c.id).unwrap_or(Uuid::nil()))
    .bind(min_sent_at)
    .bind(limit)
    .fetch_all(pool)
    .await
}

pub async fn get_chat_device_cursor(
    pool: &DbPool,
    app_id: Uuid,
    user_id: Uuid,
    device_id: &str,
) -> Result<Option<ChatDeviceCursorRow>, sqlx::Error> {
    sqlx::query_as::<_, ChatDeviceCursorRow>(
        "SELECT * FROM chat_device_cursors WHERE app_id = $1 AND user_id = $2 AND device_id = $3",
    )
    .bind(app_id)
    .bind(user_id)
    .bind(device_id)
    .fetch_optional(pool)
    .await
}

/// Moves a device's cursor forward to `message` (creating it on first use); returns the
/// stored row when the cursor now sits at `message`, `None` when it was already further
/// ahead. Every acknowledgement refreshes `updated_at` so an active device is never swept.
/// Moves `device_id`'s cursor to the directed message `message_id` if that message is addressed
/// to `user_id` (tombstones included) and lies past the cursor; older acknowledgements only
/// refresh `updated_at`. `None` when there is no such message for the user.
pub async fn advance_chat_device_cursor(
    pool: &DbPool,
    app_id: Uuid,
    user_id: Uuid,
    device_id: &str,
    message_id: Uuid,
) -> Result<Option<ChatDeviceCursorRow>, sqlx::Error> {
    sqlx::query_as::<_, ChatDeviceCursorRow>(
        r#"INSERT INTO chat_device_cursors
             (app_id, user_id, device_id, message_id, message_sent_at)
           SELECT m.app_id, m.to_user_id, $3, m.id, m.sent_at FROM chat_messages m
            WHERE m.app_id = $1 AND m.to_user_id = $2 AND m.id = $4
           ON CONFLICT (app_id, user_id, device_id) DO UPDATE
             SET message_id = CASE
                   WHEN (chat_device_cursors.message_sent_at, chat_device_cursors.message_id)
                        < (EXCLUDED.message_sent_at, EXCLUDED.message_id)
                   THEN EXCLUDED.message_id ELSE chat_device_cursors.message_id END,
                 message_sent_at = GREATEST(chat_device_cursors.message_sent_at,
                                            EXCLUDED.message_sent_at),
                 updated_at = NOW()
           RETURNING *"#,
    )
    .bind(app_id)
    .bind(user_id)
    .bind(device_id)
    .bind(message_id)
    .fetch_optional(pool)
    .await
}

pub async fn list_chat_device_cursors(
    pool: &DbPool,
    app_id: Uuid,
    user_id: Uuid,
) -> Result<Vec<ChatDeviceCursorRow>, sqlx::Error> {
    sqlx::query_as::<_, ChatDeviceCursorRow>(
        "SELECT * FROM chat_device_cursors WHERE app_id = $1 AND user_id = $2 \
         ORDER BY updated_at DESC, device_id",
    )
    .bind(app_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn delete_chat_device_cursor(
    pool: &DbPool,
    app_id: Uuid,
    user_id: Uuid,
    device_id: &str,
) -> Result<bool, sqlx::Error> {
    let r = sqlx::query(
        "DELETE FROM chat_device_cursors WHERE app_id = $1 AND user_id = $2 AND device_id = $3",
    )
    .bind(app_id)
    .bind(user_id)
    .bind(device_id)
    .execute(pool)
    .await?;
    Ok(r.rows_affected() > 0)
}

/// Drops cursors of devices that have not acknowledged anything since `cutoff`.
pub async fn delete_chat_device_cursors_before(
    pool: &DbPool,
    cutoff: DateTime<Utc>,
) -> Result<u64, sqlx::Error> {
    let r = sqlx::query("DELETE FROM chat_device_cursors WHERE updated_at < $1")
        .bind(cutoff)
        .execute(pool)
        .await?;
    Ok(r.rows_affected())
}

// ── Webhook Queries ──

// ── Transcript Queries (stt.persist) ──

/// Stores a delivered live transcript. Idempotent on `id` (a resumed node may replay).
pub async fn insert_transcript(pool: &DbPool, t: &TranscriptRow) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"INSERT INTO transcripts
             (id, app_id, channel_id, user_id, text, language, started_at, duration_ms, words, node_id, created_at)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
           ON CONFLICT (id) DO NOTHING"#,
    )
    .bind(t.id)
    .bind(t.app_id)
    .bind(t.channel_id)
    .bind(t.user_id)
    .bind(&t.text)
    .bind(&t.language)
    .bind(t.started_at)
    .bind(t.duration_ms)
    .bind(&t.words)
    .bind(t.node_id)
    .bind(t.created_at)
    .execute(pool)
    .await?;
    Ok(())
}

/// Stores a translation of transcript `transcript_id` into `language`; the first writer wins
/// (every node translates the same segment for its own listeners). `false` when the transcript
/// row does not exist (not persisted, or already swept).
pub async fn insert_transcript_translation(
    pool: &DbPool,
    app_id: Uuid,
    transcript_id: Uuid,
    language: &str,
    text: &str,
) -> Result<bool, sqlx::Error> {
    let r = sqlx::query(
        r#"INSERT INTO transcript_translations (transcript_id, language, text)
           SELECT id, $3, $4 FROM transcripts WHERE id = $2 AND app_id = $1
           ON CONFLICT (transcript_id, language) DO NOTHING"#,
    )
    .bind(app_id)
    .bind(transcript_id)
    .bind(language)
    .bind(text)
    .execute(pool)
    .await?;
    Ok(r.rows_affected() > 0)
}

fn transcript_page_order(forward: bool) -> &'static str {
    if forward {
        "started_at ASC, id ASC"
    } else {
        "started_at DESC, id DESC"
    }
}

/// Page of a channel's stored transcripts strictly between the cursors (`before` = older
/// than, `after` = newer than), optionally of one speaker; `forward` orders oldest first.
#[allow(clippy::too_many_arguments)]
pub async fn list_channel_transcripts(
    pool: &DbPool,
    app_id: Uuid,
    channel_id: Uuid,
    user_id: Option<Uuid>,
    before: Option<TranscriptCursor>,
    after: Option<TranscriptCursor>,
    forward: bool,
    limit: i64,
) -> Result<Vec<TranscriptRow>, sqlx::Error> {
    sqlx::query_as::<_, TranscriptRow>(sqlx::AssertSqlSafe(format!(
        r#"SELECT * FROM transcripts
           WHERE app_id = $1 AND channel_id = $2
             AND ($3::uuid IS NULL OR user_id = $3)
             AND ($4::timestamptz IS NULL OR (started_at, id) < ($4, $5::uuid))
             AND ($6::timestamptz IS NULL OR (started_at, id) > ($6, $7::uuid))
           ORDER BY {} LIMIT $8"#,
        transcript_page_order(forward)
    )))
    .bind(app_id)
    .bind(channel_id)
    .bind(user_id)
    .bind(before.map(|c| c.started_at))
    .bind(before.map(|c| c.id))
    .bind(after.map(|c| c.started_at))
    .bind(after.map(|c| c.id))
    .bind(limit)
    .fetch_all(pool)
    .await
}

/// Page of everything one user said (all channels), see [`list_channel_transcripts`].
pub async fn list_user_transcripts(
    pool: &DbPool,
    app_id: Uuid,
    user_id: Uuid,
    before: Option<TranscriptCursor>,
    after: Option<TranscriptCursor>,
    forward: bool,
    limit: i64,
) -> Result<Vec<TranscriptRow>, sqlx::Error> {
    sqlx::query_as::<_, TranscriptRow>(sqlx::AssertSqlSafe(format!(
        r#"SELECT * FROM transcripts
           WHERE app_id = $1 AND user_id = $2
             AND ($3::timestamptz IS NULL OR (started_at, id) < ($3, $4::uuid))
             AND ($5::timestamptz IS NULL OR (started_at, id) > ($5, $6::uuid))
           ORDER BY {} LIMIT $7"#,
        transcript_page_order(forward)
    )))
    .bind(app_id)
    .bind(user_id)
    .bind(before.map(|c| c.started_at))
    .bind(before.map(|c| c.id))
    .bind(after.map(|c| c.started_at))
    .bind(after.map(|c| c.id))
    .bind(limit)
    .fetch_all(pool)
    .await
}

/// Translations of the given transcripts, in `(transcript_id, language)` order.
pub async fn list_transcript_translations(
    pool: &DbPool,
    transcript_ids: &[Uuid],
) -> Result<Vec<TranscriptTranslationRow>, sqlx::Error> {
    if transcript_ids.is_empty() {
        return Ok(Vec::new());
    }
    sqlx::query_as::<_, TranscriptTranslationRow>(
        r#"SELECT * FROM transcript_translations WHERE transcript_id = ANY($1)
           ORDER BY transcript_id, language"#,
    )
    .bind(transcript_ids)
    .fetch_all(pool)
    .await
}

/// Newest `limit` transcripts of a user for the data export.
pub async fn export_user_transcripts(
    pool: &DbPool,
    app_id: Uuid,
    user_id: Uuid,
    limit: i64,
) -> Result<Vec<TranscriptRow>, sqlx::Error> {
    sqlx::query_as::<_, TranscriptRow>(
        r#"SELECT * FROM transcripts WHERE app_id = $1 AND user_id = $2
           ORDER BY started_at DESC, id DESC LIMIT $3"#,
    )
    .bind(app_id)
    .bind(user_id)
    .bind(limit)
    .fetch_all(pool)
    .await
}

/// Deletes one stored transcript (translations cascade); `false` when it does not exist in
/// `app_id`.
pub async fn delete_transcript(
    pool: &DbPool,
    app_id: Uuid,
    transcript_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let r = sqlx::query("DELETE FROM transcripts WHERE app_id = $1 AND id = $2")
        .bind(app_id)
        .bind(transcript_id)
        .execute(pool)
        .await?;
    Ok(r.rows_affected() > 0)
}

/// Deletes every stored transcript of a channel; returns the row count.
pub async fn delete_channel_transcripts(
    pool: &DbPool,
    app_id: Uuid,
    channel_id: Uuid,
) -> Result<u64, sqlx::Error> {
    let r = sqlx::query("DELETE FROM transcripts WHERE app_id = $1 AND channel_id = $2")
        .bind(app_id)
        .bind(channel_id)
        .execute(pool)
        .await?;
    Ok(r.rows_affected())
}

/// Retention sweep: removes transcripts that started before `cutoff`, `batch` at a time.
pub async fn delete_transcripts_before(
    pool: &DbPool,
    cutoff: DateTime<Utc>,
    batch: i64,
) -> Result<u64, sqlx::Error> {
    let r = sqlx::query(
        r#"DELETE FROM transcripts WHERE id IN
             (SELECT id FROM transcripts WHERE started_at < $1 ORDER BY started_at LIMIT $2)"#,
    )
    .bind(cutoff)
    .bind(batch)
    .execute(pool)
    .await?;
    Ok(r.rows_affected())
}

// ── Webhook Queries ──

pub async fn insert_webhook(
    pool: &DbPool,
    w: &WebhookSubscriptionRow,
) -> Result<WebhookSubscriptionRow, sqlx::Error> {
    sqlx::query_as::<_, WebhookSubscriptionRow>(
        r#"INSERT INTO webhook_subscriptions (id, app_id, url, secret, events, description, enabled, created_at, updated_at)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $8) RETURNING *"#,
    )
    .bind(w.id).bind(w.app_id).bind(&w.url).bind(&w.secret).bind(&w.events)
    .bind(&w.description).bind(w.enabled).bind(w.created_at)
    .fetch_one(pool).await
}

pub async fn get_webhook(
    pool: &DbPool,
    app_id: Uuid,
    id: Uuid,
) -> Result<Option<WebhookSubscriptionRow>, sqlx::Error> {
    sqlx::query_as::<_, WebhookSubscriptionRow>(
        "SELECT * FROM webhook_subscriptions WHERE app_id = $1 AND id = $2",
    )
    .bind(app_id)
    .bind(id)
    .fetch_optional(pool)
    .await
}

pub async fn list_webhooks(
    pool: &DbPool,
    app_id: Uuid,
) -> Result<Vec<WebhookSubscriptionRow>, sqlx::Error> {
    sqlx::query_as::<_, WebhookSubscriptionRow>(
        "SELECT * FROM webhook_subscriptions WHERE app_id = $1 ORDER BY created_at",
    )
    .bind(app_id)
    .fetch_all(pool)
    .await
}

pub async fn list_enabled_webhooks(
    pool: &DbPool,
    app_id: Uuid,
) -> Result<Vec<WebhookSubscriptionRow>, sqlx::Error> {
    sqlx::query_as::<_, WebhookSubscriptionRow>(
        "SELECT * FROM webhook_subscriptions WHERE app_id = $1 AND enabled ORDER BY created_at",
    )
    .bind(app_id)
    .fetch_all(pool)
    .await
}

pub async fn count_webhooks(pool: &DbPool, app_id: Uuid) -> Result<i64, sqlx::Error> {
    let row: (i64,) =
        sqlx::query_as("SELECT COUNT(*) FROM webhook_subscriptions WHERE app_id = $1")
            .bind(app_id)
            .fetch_one(pool)
            .await?;
    Ok(row.0)
}

/// Partial update; `None` keeps the current value. Re-enabling resets the failure counter.
pub async fn update_webhook(
    pool: &DbPool,
    app_id: Uuid,
    id: Uuid,
    url: Option<&str>,
    events: Option<&[String]>,
    description: Option<Option<&str>>,
    enabled: Option<bool>,
) -> Result<Option<WebhookSubscriptionRow>, sqlx::Error> {
    sqlx::query_as::<_, WebhookSubscriptionRow>(
        r#"UPDATE webhook_subscriptions SET
               url = COALESCE($3, url),
               events = COALESCE($4, events),
               description = CASE WHEN $5 THEN $6 ELSE description END,
               enabled = COALESCE($7, enabled),
               consecutive_failures = CASE WHEN $7 THEN 0 ELSE consecutive_failures END,
               updated_at = NOW()
           WHERE app_id = $1 AND id = $2 RETURNING *"#,
    )
    .bind(app_id)
    .bind(id)
    .bind(url)
    .bind(events)
    .bind(description.is_some())
    .bind(description.flatten())
    .bind(enabled)
    .fetch_optional(pool)
    .await
}

pub async fn rotate_webhook_secret(
    pool: &DbPool,
    app_id: Uuid,
    id: Uuid,
    secret: &str,
) -> Result<Option<WebhookSubscriptionRow>, sqlx::Error> {
    sqlx::query_as::<_, WebhookSubscriptionRow>(
        "UPDATE webhook_subscriptions SET secret = $3, updated_at = NOW() WHERE app_id = $1 AND id = $2 RETURNING *",
    )
    .bind(app_id)
    .bind(id)
    .bind(secret)
    .fetch_optional(pool)
    .await
}

pub async fn delete_webhook(pool: &DbPool, app_id: Uuid, id: Uuid) -> Result<bool, sqlx::Error> {
    let r = sqlx::query("DELETE FROM webhook_subscriptions WHERE app_id = $1 AND id = $2")
        .bind(app_id)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(r.rows_affected() > 0)
}

/// Enqueues a delivery unless the subscription already has `max_pending` undelivered rows
/// (dead endpoint). Returns `false` when dropped.
pub async fn enqueue_webhook_delivery(
    pool: &DbPool,
    d: &WebhookDeliveryRow,
    max_pending: i64,
) -> Result<bool, sqlx::Error> {
    let r = sqlx::query(
        r#"INSERT INTO webhook_deliveries (id, subscription_id, app_id, event_id, event_type, payload, status, attempts, next_attempt_at, created_at)
           SELECT $1, $2, $3, $4, $5, $6, 'pending', 0, $7, $7
           WHERE (SELECT COUNT(*) FROM webhook_deliveries WHERE subscription_id = $2 AND status = 'pending') < $8"#,
    )
    .bind(d.id).bind(d.subscription_id).bind(d.app_id).bind(d.event_id).bind(&d.event_type)
    .bind(&d.payload).bind(d.created_at).bind(max_pending)
    .execute(pool).await?;
    Ok(r.rows_affected() > 0)
}

/// Leases up to `limit` due deliveries for `lease` seconds (skipping rows another node holds)
/// and counts the attempt. Rows whose lease expired are picked up again, so a node crash
/// mid-delivery costs at most one duplicate.
pub async fn lease_due_webhook_deliveries(
    pool: &DbPool,
    limit: i64,
    lease_secs: i64,
) -> Result<Vec<WebhookDeliveryRow>, sqlx::Error> {
    sqlx::query_as::<_, WebhookDeliveryRow>(
        r#"UPDATE webhook_deliveries d
           SET leased_until = NOW() + make_interval(secs => $2), attempts = d.attempts + 1
           FROM (
               SELECT id FROM webhook_deliveries
               WHERE status = 'pending' AND next_attempt_at <= NOW()
                 AND (leased_until IS NULL OR leased_until < NOW())
               ORDER BY next_attempt_at
               LIMIT $1
               FOR UPDATE SKIP LOCKED
           ) due
           WHERE d.id = due.id
           RETURNING d.*"#,
    )
    .bind(limit)
    .bind(lease_secs as f64)
    .fetch_all(pool)
    .await
}

pub async fn mark_webhook_delivered(
    pool: &DbPool,
    id: Uuid,
    status: i16,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"UPDATE webhook_deliveries SET status = 'delivered', delivered_at = NOW(), leased_until = NULL,
               last_status = $2, last_error = NULL WHERE id = $1"#,
    )
    .bind(id)
    .bind(status)
    .execute(pool)
    .await?;
    Ok(())
}

/// Records a failed attempt: schedules the retry at `next_attempt_at`, or gives up (`failed`)
/// when `None`.
pub async fn mark_webhook_attempt_failed(
    pool: &DbPool,
    id: Uuid,
    status: Option<i16>,
    error: &str,
    next_attempt_at: Option<DateTime<Utc>>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"UPDATE webhook_deliveries SET
               status = CASE WHEN $4::timestamptz IS NULL THEN 'failed' ELSE 'pending' END,
               next_attempt_at = COALESCE($4, next_attempt_at),
               leased_until = NULL, last_status = $2, last_error = $3
           WHERE id = $1"#,
    )
    .bind(id)
    .bind(status)
    .bind(error)
    .bind(next_attempt_at)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn record_webhook_result(
    pool: &DbPool,
    subscription_id: Uuid,
    ok: bool,
    status: Option<i16>,
    error: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"UPDATE webhook_subscriptions SET
               last_delivery_at = NOW(), last_status = $3, last_error = $4,
               consecutive_failures = CASE WHEN $2 THEN 0 ELSE consecutive_failures + 1 END
           WHERE id = $1"#,
    )
    .bind(subscription_id)
    .bind(ok)
    .bind(status)
    .bind(error)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list_webhook_deliveries(
    pool: &DbPool,
    app_id: Uuid,
    subscription_id: Uuid,
    status: Option<&str>,
    limit: i64,
    offset: i64,
) -> Result<Vec<WebhookDeliveryRow>, sqlx::Error> {
    sqlx::query_as::<_, WebhookDeliveryRow>(
        r#"SELECT * FROM webhook_deliveries
           WHERE app_id = $1 AND subscription_id = $2 AND ($3::text IS NULL OR status = $3)
           ORDER BY created_at DESC LIMIT $4 OFFSET $5"#,
    )
    .bind(app_id)
    .bind(subscription_id)
    .bind(status)
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await
}

pub async fn get_webhook_delivery(
    pool: &DbPool,
    app_id: Uuid,
    subscription_id: Uuid,
    id: Uuid,
) -> Result<Option<WebhookDeliveryRow>, sqlx::Error> {
    sqlx::query_as::<_, WebhookDeliveryRow>(
        "SELECT * FROM webhook_deliveries WHERE app_id = $1 AND subscription_id = $2 AND id = $3",
    )
    .bind(app_id)
    .bind(subscription_id)
    .bind(id)
    .fetch_optional(pool)
    .await
}

/// Puts a delivered/failed row back in the queue for an immediate attempt.
pub async fn requeue_webhook_delivery(
    pool: &DbPool,
    app_id: Uuid,
    subscription_id: Uuid,
    id: Uuid,
) -> Result<Option<WebhookDeliveryRow>, sqlx::Error> {
    sqlx::query_as::<_, WebhookDeliveryRow>(
        r#"UPDATE webhook_deliveries SET status = 'pending', attempts = 0, next_attempt_at = NOW(),
               leased_until = NULL, delivered_at = NULL
           WHERE app_id = $1 AND subscription_id = $2 AND id = $3 RETURNING *"#,
    )
    .bind(app_id)
    .bind(subscription_id)
    .bind(id)
    .fetch_optional(pool)
    .await
}

pub async fn delete_finished_webhook_deliveries_before(
    pool: &DbPool,
    cutoff: DateTime<Utc>,
) -> Result<u64, sqlx::Error> {
    let r =
        sqlx::query("DELETE FROM webhook_deliveries WHERE status <> 'pending' AND created_at < $1")
            .bind(cutoff)
            .execute(pool)
            .await?;
    Ok(r.rows_affected())
}

/// Open memberships of every live channel in the app (with the member's display name and the
/// channel type), for `webhook.resync` snapshots.
pub async fn list_active_channel_members(
    pool: &DbPool,
    app_id: Uuid,
) -> Result<Vec<ActiveMemberRow>, sqlx::Error> {
    sqlx::query_as::<_, ActiveMemberRow>(
        r#"SELECT m.channel_id, c.channel_type, m.user_id, u.display_name, m.session_id,
                  m.role, m.is_muted, m.is_server_muted, m.ssrc, m.joined_at
           FROM channel_memberships m
           JOIN channels c ON c.id = m.channel_id
           JOIN users u ON u.id = m.user_id
           WHERE c.app_id = $1 AND c.deleted_at IS NULL AND m.left_at IS NULL
           ORDER BY m.channel_id, m.joined_at"#,
    )
    .bind(app_id)
    .fetch_all(pool)
    .await
}

// ── Media Node Queries ──

pub async fn upsert_media_node(
    pool: &DbPool,
    node: &MediaNodeRow,
) -> Result<MediaNodeRow, sqlx::Error> {
    sqlx::query_as::<_, MediaNodeRow>(
        r#"INSERT INTO media_nodes (id, region, address, media_port, api_port, capacity, active_channels, active_participants, cpu_usage, memory_usage, bandwidth_in_mbps, bandwidth_out_mbps, healthy, version, last_heartbeat, registered_at, cascade_port, ws_url, api_url, latitude, longitude, address_ipv6, relay_only)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19, $20, $21, $22, $23)
           ON CONFLICT (id) DO UPDATE SET
             region = EXCLUDED.region, address = EXCLUDED.address, media_port = EXCLUDED.media_port,
             address_ipv6 = EXCLUDED.address_ipv6,
             api_port = EXCLUDED.api_port, cascade_port = EXCLUDED.cascade_port, version = EXCLUDED.version,
             ws_url = EXCLUDED.ws_url, api_url = EXCLUDED.api_url,
             latitude = EXCLUDED.latitude, longitude = EXCLUDED.longitude,
             capacity = EXCLUDED.capacity, relay_only = EXCLUDED.relay_only,
             active_channels = EXCLUDED.active_channels, active_participants = EXCLUDED.active_participants,
             cpu_usage = EXCLUDED.cpu_usage, memory_usage = EXCLUDED.memory_usage,
             bandwidth_in_mbps = EXCLUDED.bandwidth_in_mbps, bandwidth_out_mbps = EXCLUDED.bandwidth_out_mbps,
             healthy = EXCLUDED.healthy, last_heartbeat = EXCLUDED.last_heartbeat
           RETURNING *"#
    )
    .bind(node.id).bind(&node.region).bind(&node.address).bind(node.media_port)
    .bind(node.api_port).bind(node.capacity).bind(node.active_channels)
    .bind(node.active_participants).bind(node.cpu_usage).bind(node.memory_usage)
    .bind(node.bandwidth_in_mbps).bind(node.bandwidth_out_mbps)
    .bind(node.healthy).bind(&node.version).bind(node.last_heartbeat).bind(node.registered_at)
    .bind(node.cascade_port)
    .bind(&node.ws_url).bind(&node.api_url).bind(node.latitude).bind(node.longitude)
    .bind(&node.address_ipv6)
    .bind(node.relay_only)
    .fetch_one(pool).await
}

/// `(channel_id, media_node_id)` pairs for every live membership of the given channels that
/// is hosted on a node other than `local_node`. Drives automatic cascade topology.
pub async fn remote_nodes_for_channels(
    pool: &DbPool,
    channel_ids: &[Uuid],
    local_node: Uuid,
) -> Result<Vec<(Uuid, Uuid)>, sqlx::Error> {
    if channel_ids.is_empty() {
        return Ok(Vec::new());
    }
    sqlx::query_as::<_, (Uuid, Uuid)>(
        r#"SELECT DISTINCT m.channel_id, s.media_node_id
           FROM channel_memberships m
           JOIN sessions s ON s.id = m.session_id
           WHERE m.channel_id = ANY($1)
             AND m.left_at IS NULL
             AND s.disconnected_at IS NULL
             AND s.media_node_id <> $2
           UNION
           SELECT ls.channel_id, ls.node_id
           FROM live_streams ls
           JOIN media_nodes n ON n.id = ls.node_id AND n.healthy
           WHERE ls.channel_id = ANY($1) AND ls.node_id <> $2"#,
    )
    .bind(channel_ids)
    .bind(local_node)
    .fetch_all(pool)
    .await
}

/// `(channel_id, media_node_id)` pairs for every channel that currently has live memberships
/// (or live streams) on more than one node — including nodes this node does not share a
/// channel with. Drives the `region_tree` cascade topology, where a hub forwards channels it
/// does not host.
pub async fn multi_node_channel_hosts(pool: &DbPool) -> Result<Vec<(Uuid, Uuid)>, sqlx::Error> {
    sqlx::query_as::<_, (Uuid, Uuid)>(
        r#"WITH live AS (
               SELECT DISTINCT m.channel_id, s.media_node_id
               FROM channel_memberships m
               JOIN sessions s ON s.id = m.session_id
               WHERE m.left_at IS NULL AND s.disconnected_at IS NULL
               UNION
               SELECT ls.channel_id, ls.node_id
               FROM live_streams ls
               JOIN media_nodes n ON n.id = ls.node_id AND n.healthy
           )
           SELECT channel_id, media_node_id FROM live
           WHERE channel_id IN (
               SELECT channel_id FROM live GROUP BY channel_id HAVING COUNT(*) > 1
           )"#,
    )
    .fetch_all(pool)
    .await
}

pub async fn get_healthy_media_nodes(
    pool: &DbPool,
    region: Option<&str>,
) -> Result<Vec<MediaNodeRow>, sqlx::Error> {
    match region {
        Some(r) => {
            sqlx::query_as::<_, MediaNodeRow>(
                "SELECT * FROM media_nodes WHERE healthy = true AND region = $1 ORDER BY active_participants ASC"
            ).bind(r).fetch_all(pool).await
        }
        None => {
            sqlx::query_as::<_, MediaNodeRow>(
                "SELECT * FROM media_nodes WHERE healthy = true ORDER BY active_participants ASC"
            ).fetch_all(pool).await
        }
    }
}

pub async fn get_all_media_nodes(pool: &DbPool) -> Result<Vec<MediaNodeRow>, sqlx::Error> {
    sqlx::query_as::<_, MediaNodeRow>("SELECT * FROM media_nodes ORDER BY region, address")
        .fetch_all(pool)
        .await
}

pub async fn mark_node_unhealthy(pool: &DbPool, node_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE media_nodes SET healthy = false WHERE id = $1")
        .bind(node_id)
        .execute(pool)
        .await?;
    Ok(())
}

/// Starts (`Some(reason)`) or ends (`None`) an operator drain. Returns the updated row, or
/// `None` when the node is unknown. Heartbeats never touch these columns.
pub async fn set_media_node_drain(
    pool: &DbPool,
    node_id: Uuid,
    drain: Option<(Option<&str>, Uuid)>,
) -> Result<Option<MediaNodeRow>, sqlx::Error> {
    match drain {
        Some((reason, by)) => {
            sqlx::query_as::<_, MediaNodeRow>(
                r#"UPDATE media_nodes
                   SET draining = true, drain_reason = $2,
                       draining_since = COALESCE(CASE WHEN draining THEN draining_since END, NOW()),
                       drained_by = $3
                   WHERE id = $1
                   RETURNING *"#,
            )
            .bind(node_id)
            .bind(reason)
            .bind(by)
            .fetch_optional(pool)
            .await
        }
        None => {
            sqlx::query_as::<_, MediaNodeRow>(
                r#"UPDATE media_nodes
                   SET draining = false, drain_reason = NULL, draining_since = NULL, drained_by = NULL
                   WHERE id = $1
                   RETURNING *"#,
            )
            .bind(node_id)
            .fetch_optional(pool)
            .await
        }
    }
}

pub async fn delete_media_node(pool: &DbPool, node_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM media_nodes WHERE id = $1")
        .bind(node_id)
        .execute(pool)
        .await?;
    Ok(())
}

// ── Cascade link measurements ──

/// Replaces the link table of `node_id` with `links` (`(peer_id, transport, rtt_ms)`): peers
/// that are no longer confirmed disappear, and `media_nodes.links_reported_at` is stamped even
/// when the node confirms nobody. Peers that left the registry meanwhile are skipped.
pub async fn replace_media_node_links(
    pool: &DbPool,
    node_id: Uuid,
    links: &[(Uuid, &str, i32)],
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    let keep: Vec<Uuid> = links.iter().map(|(peer, _, _)| *peer).collect();
    sqlx::query("DELETE FROM media_node_links WHERE node_id = $1 AND NOT (peer_id = ANY($2))")
        .bind(node_id)
        .bind(&keep)
        .execute(&mut *tx)
        .await?;
    for (peer, transport, rtt_ms) in links {
        sqlx::query(
            r#"INSERT INTO media_node_links (node_id, peer_id, transport, rtt_ms, measured_at)
               SELECT $1, $2, $3, $4, NOW()
               WHERE EXISTS (SELECT 1 FROM media_nodes WHERE id = $2)
               ON CONFLICT (node_id, peer_id) DO UPDATE SET
                 transport = EXCLUDED.transport, rtt_ms = EXCLUDED.rtt_ms,
                 measured_at = EXCLUDED.measured_at"#,
        )
        .bind(node_id)
        .bind(peer)
        .bind(transport)
        .bind(rtt_ms)
        .execute(&mut *tx)
        .await?;
    }
    sqlx::query("UPDATE media_nodes SET links_reported_at = NOW() WHERE id = $1")
        .bind(node_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await
}

/// Links measured within the last `max_age_secs` seconds, fleet-wide, plus the ids of the
/// nodes that published a link table in that window (`(links, reporters)`).
pub async fn fresh_media_node_links(
    pool: &DbPool,
    max_age_secs: i64,
) -> Result<(Vec<MediaNodeLinkRow>, Vec<Uuid>), sqlx::Error> {
    let links = sqlx::query_as::<_, MediaNodeLinkRow>(
        r#"SELECT node_id, peer_id, transport, rtt_ms, measured_at
           FROM media_node_links
           WHERE measured_at > NOW() - make_interval(secs => $1)
           ORDER BY node_id, peer_id"#,
    )
    .bind(max_age_secs as f64)
    .fetch_all(pool)
    .await?;
    let reporters: Vec<(Uuid,)> = sqlx::query_as(
        r#"SELECT id FROM media_nodes
           WHERE links_reported_at > NOW() - make_interval(secs => $1)
           ORDER BY id"#,
    )
    .bind(max_age_secs as f64)
    .fetch_all(pool)
    .await?;
    Ok((links, reporters.into_iter().map(|(id,)| id).collect()))
}

/// Every stored link (any age) with the reporting node's freshness, for the operator API.
pub async fn list_media_node_links(pool: &DbPool) -> Result<Vec<MediaNodeLinkRow>, sqlx::Error> {
    sqlx::query_as::<_, MediaNodeLinkRow>(
        r#"SELECT node_id, peer_id, transport, rtt_ms, measured_at
           FROM media_node_links ORDER BY node_id, peer_id"#,
    )
    .fetch_all(pool)
    .await
}

// ── Live stream directory ──

/// Publishes (or refreshes) one live stream owned by `row.node_id`.
pub async fn upsert_live_stream(pool: &DbPool, row: &LiveStreamRow) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"INSERT INTO live_streams (id, node_id, app_id, channel_id, mode, format, mix, state,
                users, label, push_url, started_at, updated_at, frames_sent, frames_dropped,
                reconnects, consent)
           SELECT $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, NOW(), $13, $14, $15, $16
           WHERE EXISTS (SELECT 1 FROM media_nodes WHERE id = $2)
           ON CONFLICT (id) DO UPDATE SET
             state = EXCLUDED.state, updated_at = EXCLUDED.updated_at,
             frames_sent = EXCLUDED.frames_sent, frames_dropped = EXCLUDED.frames_dropped,
             reconnects = EXCLUDED.reconnects, consent = EXCLUDED.consent"#,
    )
    .bind(row.id)
    .bind(row.node_id)
    .bind(row.app_id)
    .bind(row.channel_id)
    .bind(&row.mode)
    .bind(&row.format)
    .bind(row.mix)
    .bind(&row.state)
    .bind(&row.users)
    .bind(&row.label)
    .bind(&row.push_url)
    .bind(row.started_at)
    .bind(row.frames_sent)
    .bind(row.frames_dropped)
    .bind(row.reconnects)
    .bind(&row.consent)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn delete_live_stream(pool: &DbPool, id: Uuid) -> Result<bool, sqlx::Error> {
    let res = sqlx::query("DELETE FROM live_streams WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(res.rows_affected() > 0)
}

/// Drops every stream a node published except `keep` (the streams it still owns).
pub async fn prune_live_streams(
    pool: &DbPool,
    node_id: Uuid,
    keep: &[Uuid],
) -> Result<u64, sqlx::Error> {
    let res = sqlx::query("DELETE FROM live_streams WHERE node_id = $1 AND NOT (id = ANY($2))")
        .bind(node_id)
        .bind(keep)
        .execute(pool)
        .await?;
    Ok(res.rows_affected())
}

/// Drops the directory entries of a node that left the fleet.
pub async fn delete_node_live_streams(pool: &DbPool, node_id: Uuid) -> Result<u64, sqlx::Error> {
    let res = sqlx::query("DELETE FROM live_streams WHERE node_id = $1")
        .bind(node_id)
        .execute(pool)
        .await?;
    Ok(res.rows_affected())
}

pub async fn get_live_stream(
    pool: &DbPool,
    app_id: Uuid,
    id: Uuid,
) -> Result<Option<LiveStreamRow>, sqlx::Error> {
    sqlx::query_as::<_, LiveStreamRow>("SELECT * FROM live_streams WHERE app_id = $1 AND id = $2")
        .bind(app_id)
        .bind(id)
        .fetch_optional(pool)
        .await
}

/// Streams of `app_id` published by nodes other than `exclude_node`, optionally for one
/// channel.
pub async fn list_remote_live_streams(
    pool: &DbPool,
    app_id: Uuid,
    channel_id: Option<Uuid>,
    exclude_node: Uuid,
) -> Result<Vec<LiveStreamRow>, sqlx::Error> {
    sqlx::query_as::<_, LiveStreamRow>(
        r#"SELECT ls.* FROM live_streams ls
           JOIN media_nodes n ON n.id = ls.node_id AND n.healthy
           WHERE ls.app_id = $1 AND ls.node_id <> $2
             AND ($3::uuid IS NULL OR ls.channel_id = $3)
           ORDER BY ls.started_at"#,
    )
    .bind(app_id)
    .bind(exclude_node)
    .bind(channel_id)
    .fetch_all(pool)
    .await
}

// ── Audit Log Queries ──

pub async fn insert_audit_log(pool: &DbPool, entry: &AuditLogRow) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"INSERT INTO audit_log (id, app_id, actor_id, action, target_type, target_id, details, ip_address, previous_hash, hash, created_at)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)"#
    )
    .bind(entry.id).bind(entry.app_id).bind(entry.actor_id)
    .bind(&entry.action).bind(&entry.target_type).bind(&entry.target_id)
    .bind(&entry.details).bind(&entry.ip_address)
    .bind(&entry.previous_hash).bind(&entry.hash).bind(entry.created_at)
    .execute(pool).await?;
    Ok(())
}

pub async fn list_audit_logs(
    pool: &DbPool,
    app_id: Option<Uuid>,
    limit: i64,
    offset: i64,
) -> Result<Vec<AuditLogRow>, sqlx::Error> {
    match app_id {
        Some(aid) => sqlx::query_as::<_, AuditLogRow>(
            "SELECT * FROM audit_log WHERE app_id = $1 ORDER BY created_at DESC LIMIT $2 OFFSET $3",
        )
        .bind(aid)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await,
        None => {
            sqlx::query_as::<_, AuditLogRow>(
                "SELECT * FROM audit_log ORDER BY created_at DESC LIMIT $1 OFFSET $2",
            )
            .bind(limit)
            .bind(offset)
            .fetch_all(pool)
            .await
        }
    }
}

// ── API Key Queries ──

pub async fn create_api_key(pool: &DbPool, key: &ApiKeyRow) -> Result<ApiKeyRow, sqlx::Error> {
    sqlx::query_as::<_, ApiKeyRow>(
        r#"INSERT INTO api_keys (id, app_id, name, key_prefix, key_hash, permissions, rate_limit, active, expires_at, created_at)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) RETURNING *"#
    )
    .bind(key.id).bind(key.app_id).bind(&key.name).bind(&key.key_prefix)
    .bind(&key.key_hash).bind(&key.permissions).bind(key.rate_limit)
    .bind(key.active).bind(key.expires_at).bind(key.created_at)
    .fetch_one(pool).await
}

/// Fetch by prefix regardless of the key's state — the caller decides how to treat
/// inactive/expired keys — but never a key of a deactivated (deleted) application.
pub async fn get_api_key_by_prefix(
    pool: &DbPool,
    prefix: &str,
) -> Result<Option<ApiKeyRow>, sqlx::Error> {
    sqlx::query_as::<_, ApiKeyRow>(
        r#"SELECT k.* FROM api_keys k JOIN apps a ON a.id = k.app_id
           WHERE k.key_prefix = $1 AND a.active = true
           ORDER BY k.active DESC, k.created_at DESC LIMIT 1"#,
    )
    .bind(prefix)
    .fetch_optional(pool)
    .await
}

pub async fn revoke_api_key(pool: &DbPool, app_id: Uuid, key_id: Uuid) -> Result<u64, sqlx::Error> {
    let r = sqlx::query("UPDATE api_keys SET active = false, revoked_at = NOW() WHERE app_id = $1 AND id = $2 AND active = true")
        .bind(app_id).bind(key_id).execute(pool).await?;
    Ok(r.rows_affected())
}

pub async fn update_api_key_rate_limit(
    pool: &DbPool,
    app_id: Uuid,
    key_id: Uuid,
    rate_limit: i32,
) -> Result<Option<ApiKeyRow>, sqlx::Error> {
    sqlx::query_as::<_, ApiKeyRow>(
        "UPDATE api_keys SET rate_limit = $3 WHERE app_id = $1 AND id = $2 AND active = true RETURNING *",
    )
    .bind(app_id)
    .bind(key_id)
    .bind(rate_limit)
    .fetch_optional(pool)
    .await
}

pub async fn list_api_keys(pool: &DbPool, app_id: Uuid) -> Result<Vec<ApiKeyRow>, sqlx::Error> {
    sqlx::query_as::<_, ApiKeyRow>(
        "SELECT * FROM api_keys WHERE app_id = $1 ORDER BY created_at DESC",
    )
    .bind(app_id)
    .fetch_all(pool)
    .await
}

pub async fn touch_api_key(pool: &DbPool, key_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE api_keys SET last_used_at = NOW() WHERE id = $1")
        .bind(key_id)
        .execute(pool)
        .await?;
    Ok(())
}

// ── Admin User Queries ──

pub async fn create_admin_user(
    pool: &DbPool,
    admin: &AdminUserRow,
) -> Result<AdminUserRow, sqlx::Error> {
    sqlx::query_as::<_, AdminUserRow>(
        r#"INSERT INTO admin_users (id, email, password_hash, display_name, role, active, created_at, updated_at,
                                    auth_source, sso_issuer, sso_subject)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11) RETURNING *"#
    )
    .bind(admin.id).bind(&admin.email).bind(&admin.password_hash)
    .bind(&admin.display_name).bind(&admin.role).bind(admin.active)
    .bind(admin.created_at).bind(admin.updated_at)
    .bind(&admin.auth_source).bind(&admin.sso_issuer).bind(&admin.sso_subject)
    .fetch_one(pool).await
}

pub async fn count_admin_users(pool: &DbPool) -> Result<i64, sqlx::Error> {
    let row: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM admin_users WHERE active = true")
        .fetch_one(pool)
        .await?;
    Ok(row.0)
}

pub async fn count_active_admins_with_role(pool: &DbPool, role: &str) -> Result<i64, sqlx::Error> {
    let row: (i64,) =
        sqlx::query_as("SELECT COUNT(*) FROM admin_users WHERE active = true AND role = $1")
            .bind(role)
            .fetch_one(pool)
            .await?;
    Ok(row.0)
}

/// Every account, deactivated ones included, newest first.
pub async fn list_admin_users(pool: &DbPool) -> Result<Vec<AdminUserRow>, sqlx::Error> {
    sqlx::query_as::<_, AdminUserRow>(
        "SELECT * FROM admin_users ORDER BY active DESC, created_at DESC LIMIT 1000",
    )
    .fetch_all(pool)
    .await
}

pub async fn get_admin_by_id(pool: &DbPool, id: Uuid) -> Result<Option<AdminUserRow>, sqlx::Error> {
    sqlx::query_as::<_, AdminUserRow>("SELECT * FROM admin_users WHERE id = $1 AND active = true")
        .bind(id)
        .fetch_optional(pool)
        .await
}

pub async fn get_admin_by_id_any(
    pool: &DbPool,
    id: Uuid,
) -> Result<Option<AdminUserRow>, sqlx::Error> {
    sqlx::query_as::<_, AdminUserRow>("SELECT * FROM admin_users WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await
}

pub async fn get_admin_by_email(
    pool: &DbPool,
    email: &str,
) -> Result<Option<AdminUserRow>, sqlx::Error> {
    sqlx::query_as::<_, AdminUserRow>(
        "SELECT * FROM admin_users WHERE email = $1 AND active = true",
    )
    .bind(email)
    .fetch_optional(pool)
    .await
}

pub async fn get_admin_by_sso(
    pool: &DbPool,
    issuer: &str,
    subject: &str,
) -> Result<Option<AdminUserRow>, sqlx::Error> {
    sqlx::query_as::<_, AdminUserRow>(
        "SELECT * FROM admin_users WHERE sso_issuer = $1 AND sso_subject = $2",
    )
    .bind(issuer)
    .bind(subject)
    .fetch_optional(pool)
    .await
}

pub async fn update_admin_login(pool: &DbPool, admin_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE admin_users SET last_login_at = NOW() WHERE id = $1")
        .bind(admin_id)
        .execute(pool)
        .await?;
    Ok(())
}

/// Binds an existing account to an SSO identity (first SSO login of a password account with
/// the same email) and records the login.
pub async fn bind_admin_sso(
    pool: &DbPool,
    admin_id: Uuid,
    issuer: &str,
    subject: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"UPDATE admin_users SET sso_issuer = $2, sso_subject = $3, auth_source = 'oidc',
                                 last_login_at = NOW(), updated_at = NOW()
           WHERE id = $1"#,
    )
    .bind(admin_id)
    .bind(issuer)
    .bind(subject)
    .execute(pool)
    .await?;
    Ok(())
}

/// Role / display name / active flag edit. With `revoke_tokens` the token generation is bumped
/// so every admin JWT issued so far is refused on the next request (on every node).
pub async fn update_admin_user(
    pool: &DbPool,
    admin_id: Uuid,
    role: Option<&str>,
    display_name: Option<&str>,
    active: Option<bool>,
    revoke_tokens: bool,
) -> Result<Option<AdminUserRow>, sqlx::Error> {
    sqlx::query_as::<_, AdminUserRow>(
        r#"UPDATE admin_users SET
               role = COALESCE($2, role),
               display_name = COALESCE($3, display_name),
               active = COALESCE($4, active),
               token_generation = token_generation + CASE WHEN $5 THEN 1 ELSE 0 END,
               tokens_revoked_at = CASE WHEN $5 THEN NOW() ELSE tokens_revoked_at END,
               updated_at = NOW()
           WHERE id = $1 RETURNING *"#,
    )
    .bind(admin_id)
    .bind(role)
    .bind(display_name)
    .bind(active)
    .bind(revoke_tokens)
    .fetch_optional(pool)
    .await
}

/// New password hash; every token issued so far is revoked.
pub async fn set_admin_password(
    pool: &DbPool,
    admin_id: Uuid,
    password_hash: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"UPDATE admin_users SET password_hash = $2, token_generation = token_generation + 1,
               tokens_revoked_at = NOW(), updated_at = NOW()
           WHERE id = $1"#,
    )
    .bind(admin_id)
    .bind(password_hash)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn revoke_admin_tokens(pool: &DbPool, admin_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"UPDATE admin_users SET token_generation = token_generation + 1, tokens_revoked_at = NOW(),
               updated_at = NOW()
           WHERE id = $1"#,
    )
    .bind(admin_id)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn insert_region_selection(
    pool: &DbPool,
    row: &RegionSelectionRow,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"INSERT INTO region_selections
           (id, app_id, user_id, reporting_node_id, recommended_region, recommended_node_id,
            chosen_region, chosen_node_id, location_source, probes, created_at)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)"#,
    )
    .bind(row.id)
    .bind(row.app_id)
    .bind(row.user_id)
    .bind(&row.reporting_node_id)
    .bind(&row.recommended_region)
    .bind(&row.recommended_node_id)
    .bind(&row.chosen_region)
    .bind(&row.chosen_node_id)
    .bind(&row.location_source)
    .bind(&row.probes)
    .bind(row.created_at)
    .execute(pool)
    .await?;
    Ok(())
}

/// Per (chosen region, location source) over `[from, to)`: how often the SDK agreed with the
/// node's recommendation and the RTT it measured to the region it picked.
pub async fn region_selection_summary(
    pool: &DbPool,
    app_id: Uuid,
    from: DateTime<Utc>,
    to: DateTime<Utc>,
) -> Result<Vec<RegionSelectionSummaryRow>, sqlx::Error> {
    sqlx::query_as::<_, RegionSelectionSummaryRow>(
        r#"SELECT s.chosen_region, s.location_source,
                  COUNT(*)::bigint AS selections,
                  COUNT(*) FILTER (WHERE s.recommended_region IS NOT NULL)::bigint AS with_recommendation,
                  COUNT(*) FILTER (WHERE s.recommended_region = s.chosen_region)::bigint AS matched_recommendation,
                  percentile_cont(0.5) WITHIN GROUP (ORDER BY c.rtt) AS chosen_rtt_p50_ms,
                  percentile_cont(0.9) WITHIN GROUP (ORDER BY c.rtt) AS chosen_rtt_p90_ms
           FROM region_selections s
           LEFT JOIN LATERAL (
               SELECT (p->>'rtt_ms')::double precision AS rtt
               FROM jsonb_array_elements(s.probes) p
               WHERE p->>'node_id' = s.chosen_node_id AND jsonb_typeof(p->'rtt_ms') = 'number'
               LIMIT 1
           ) c ON true
           WHERE s.app_id = $1 AND s.created_at >= $2 AND s.created_at < $3
           GROUP BY s.chosen_region, s.location_source
           ORDER BY selections DESC, s.chosen_region"#,
    )
    .bind(app_id)
    .bind(from)
    .bind(to)
    .fetch_all(pool)
    .await
}

/// Delete region-selection reports older than `before` (retention sweep).
pub async fn prune_region_selections(
    pool: &DbPool,
    before: DateTime<Utc>,
) -> Result<u64, sqlx::Error> {
    Ok(
        sqlx::query("DELETE FROM region_selections WHERE created_at < $1")
            .bind(before)
            .execute(pool)
            .await?
            .rows_affected(),
    )
}

/// Sweep: fixes every channel whose `active_participants` disagrees with its open, counted
/// memberships (a crash between the membership write and the counter update, a channel
/// deleted over REST, …). Returns the channels corrected.
pub async fn recount_drifted_channels(pool: &DbPool) -> Result<u64, sqlx::Error> {
    let n = sqlx::query(
        r#"UPDATE channels c SET active_participants = x.n, updated_at = NOW()
           FROM (
               SELECT c2.id, (
                   SELECT COUNT(*) FROM channel_memberships m JOIN sessions s ON s.id = m.session_id
                   WHERE m.channel_id = c2.id AND m.left_at IS NULL AND s.kind <> 'service'
               )::int AS n
               FROM channels c2 WHERE c2.deleted_at IS NULL
           ) x
           WHERE x.id = c.id AND c.active_participants <> x.n"#,
    )
    .execute(pool)
    .await?
    .rows_affected();
    Ok(n)
}
