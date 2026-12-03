#[cfg(test)]
mod tests {
    use crate::{app::App, cli::CLI, environment::TestEnvironment, storage::TestStorage};

    use serde_json::json;
    use std::{collections::HashMap, rc::Rc};

    fn create_test_app(
        config: &str,
        environment: HashMap<String, String>,
    ) -> (Rc<App>, Rc<TestStorage>, Rc<TestEnvironment>) {
        let test_storage = TestStorage::new(config);
        let test_environment = TestEnvironment::new(environment);
        let app = App::new(
            Box::new(test_storage.clone()),
            Box::new(test_environment.clone()),
        )
        .unwrap();
        (app, test_storage, test_environment)
    }

    #[test]
    fn load_bad_config_works() {
        let (app, _env, _storage) = create_test_app("", HashMap::new());
        let config = app.config.borrow();
        let actual = config.value.clone();
        let expected = json!({});
        assert_eq!(actual, expected);
    }

    #[test]
    fn load_config_works() {
        let (app, _env, _storage) = create_test_app("", HashMap::new());
        let config = app.config.borrow();
        let actual = config.value.clone();
        let expected = json!({});
        assert_eq!(actual, expected);
    }

    #[test]
    fn add_path_works() {
        let (app, _env, _storage) = create_test_app("{}", HashMap::new());

        let cli = CLI::from_str("ron-rs add");

        dbg!(&cli);

        app.run(cli).unwrap();

        let config = app.config.borrow();
        let actual = config.value.clone();
        let expected = json!({ "directories": {"tests": "/tests"} });
        assert_eq!(actual, expected);
    }

    #[test]
    fn add_path_name_works() {
        let (app, _env, _storage) = create_test_app("{}", HashMap::new());

        let cli = CLI::from_str("ron-rs add foo");

        dbg!(&cli);

        app.run(cli).unwrap();

        let config = app.config.borrow();
        let actual = config.value.clone();
        let expected = json!({ "directories": {"foo": "/tests"} });
        assert_eq!(actual, expected);
    }

    #[test]
    fn add_path_name_and_path_works() {
        let (app, _env, _storage) = create_test_app("{}", HashMap::new());

        let cli = CLI::from_str("ron-rs add foo /bar");

        dbg!(&cli);

        app.run(cli).unwrap();

        let config = app.config.borrow();
        let actual = config.value.clone();
        let expected = json!({ "directories": {"foo": "/bar"} });
        assert_eq!(actual, expected);
    }

    #[test]
    fn remove_path_works() {
        let (app, _env, _storage) =
            create_test_app("{ \"directories\":{ \"foo\": \"/bar\"}}", HashMap::new());

        let cli = CLI::from_str("ron-rs remove foo");

        dbg!(&cli);

        app.run(cli).unwrap();

        let config = app.config.borrow();
        let actual = config.value.clone();
        let expected = json!({ "directories": {} });
        assert_eq!(actual, expected);
    }
}
