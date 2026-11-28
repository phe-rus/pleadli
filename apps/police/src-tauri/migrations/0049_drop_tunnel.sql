-- Remote access through a Cloudflare Tunnel is gone: offices talk to each other
-- through the Pleadli Postbox and to their own computers on the office network.
-- Whatever was saved for the tunnel (including an API token) is removed.
DROP TABLE IF EXISTS cloudflare_config;
DROP TABLE IF EXISTS cloudflare_tunnel_state;
