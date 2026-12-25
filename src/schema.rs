// @generated automatically by Diesel CLI.

diesel::table! {
    api_caches (id) {
        id -> Int4,
        created_at -> Timestamp,
        updated_at -> Timestamp,
        url -> Varchar,
        source -> Varchar,
        domain -> Varchar,
        path -> Varchar,
        query -> Varchar,
        json_data -> Jsonb,
    }
}
