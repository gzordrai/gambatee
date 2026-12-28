WITH year_sessions AS (
    SELECT
        user_id,
        duration_seconds,
        timestamp AT TIME ZONE 'Europe/Paris' AS ended_at
    FROM voice_sessions
    WHERE timestamp >= make_timestamptz($2, 1, 1, 0, 0, 0, 'Europe/Paris')
      AND timestamp < make_timestamptz($2 + 1, 1, 1, 0, 0, 0, 'Europe/Paris')
),
totals AS (
    SELECT
        user_id,
        SUM(duration_seconds)::BIGINT AS total_seconds,
        COUNT(*) AS sessions,
        RANK() OVER (ORDER BY SUM(duration_seconds) DESC) AS rank
    FROM year_sessions
    GROUP BY user_id
),
weekly AS (
    SELECT
        user_id,
        RANK() OVER (
            PARTITION BY date_trunc('week', ended_at)
            ORDER BY SUM(duration_seconds) DESC
        ) AS rank
    FROM year_sessions
    WHERE ended_at < date_trunc('week', NOW() AT TIME ZONE 'Europe/Paris')
    GROUP BY user_id, date_trunc('week', ended_at)
),
monthly AS (
    SELECT
        user_id,
        RANK() OVER (
            PARTITION BY date_trunc('month', ended_at)
            ORDER BY SUM(duration_seconds) DESC
        ) AS rank
    FROM year_sessions
    WHERE ended_at < date_trunc('month', NOW() AT TIME ZONE 'Europe/Paris')
    GROUP BY user_id, date_trunc('month', ended_at)
),
record AS (
    SELECT duration_seconds, ended_at
    FROM year_sessions
    WHERE user_id = $1
    ORDER BY duration_seconds DESC, ended_at
    LIMIT 1
),
peak AS (
    SELECT EXTRACT(HOUR FROM present_at)::INT AS hour
    FROM year_sessions,
        generate_series(
            date_trunc('hour', ended_at - duration_seconds * INTERVAL '1 second'),
            ended_at,
            INTERVAL '1 hour'
        ) AS present_at
    WHERE user_id = $1
    GROUP BY 1
    ORDER BY COUNT(*) DESC, 1
    LIMIT 1
)
SELECT
    u.username,
    t.total_seconds AS "total_seconds!",
    t.sessions AS "sessions!",
    t.rank AS "rank!",
    r.duration_seconds AS "record_seconds!",
    EXTRACT(DAY FROM r.ended_at)::INT AS "record_day!",
    EXTRACT(MONTH FROM r.ended_at)::INT AS "record_month!",
    p.hour AS "peak_hour!",
    (SELECT COUNT(*) FROM weekly w WHERE w.user_id = $1 AND w.rank = 1) AS "weekly_wins!",
    (SELECT COUNT(*) FROM monthly m WHERE m.user_id = $1 AND m.rank = 1) AS "monthly_wins!"
FROM totals t
JOIN users u ON u.user_id = t.user_id
CROSS JOIN record r
CROSS JOIN peak p
WHERE t.user_id = $1
