DELETE FROM voice_sessions s
WHERE NOT EXISTS (SELECT 1 FROM users u WHERE u.user_id = s.user_id);

ALTER TABLE voice_sessions
    DROP CONSTRAINT IF EXISTS voice_sessions_user_id_fkey,
    ADD CONSTRAINT voice_sessions_user_id_fkey
        FOREIGN KEY (user_id) REFERENCES users (user_id) ON DELETE CASCADE;
