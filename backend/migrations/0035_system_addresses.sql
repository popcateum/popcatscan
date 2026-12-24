CREATE VIEW system_addresses AS
SELECT a.address, a.name
FROM (VALUES
    ('0xfffffffffffffffffffffffffffffffffffffffe','Protocol system address'),
    ('0x0000bff46984e3725691fa540a8c7589300d8282','Builder deposit'),
    ('0x000064d678505ad48f8ccb093bc65613800e8282','Builder exit'),
    ('0x4e59b44847b379578588920ca78fbf26c0b4956c','Deterministic deployment factory')
) a(address,name)
WHERE EXISTS(SELECT FROM explorer_meta WHERE key='chain_id' AND value='1213');
