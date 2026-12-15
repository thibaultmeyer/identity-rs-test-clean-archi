diesel::table! {
    #[sql_name = "USERS"]
    user_table (id) {
        #[sql_name = "ID"]
        id -> Varchar,

        #[sql_name = "FIRST_NAME"]
        first_name -> Varchar,

        #[sql_name = "LAST_NAME"]
        last_name -> Varchar,

        #[sql_name = "USERNAME"]
        username -> Varchar,

        #[sql_name = "PASSWORD"]
        password -> Varchar,

        #[sql_name = "CREATED_AT"]
        created_at -> Timestamp,
    }
}
