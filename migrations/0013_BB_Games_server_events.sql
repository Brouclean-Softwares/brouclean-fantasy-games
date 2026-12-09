CREATE OR REPLACE FUNCTION notify_bb_games_changed()
RETURNS trigger AS $$
BEGIN
    PERFORM pg_notify('bb_games_changed', 'reload');
    RETURN NULL;
END;
$$ LANGUAGE plpgsql;

DROP TRIGGER IF EXISTS bb_games_changed ON bb_games;

CREATE TRIGGER bb_games_changed
AFTER INSERT OR UPDATE OR DELETE
ON bb_games
FOR EACH STATEMENT
EXECUTE FUNCTION notify_bb_games_changed();