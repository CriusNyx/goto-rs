#[cfg(test)]
mod tests {
    use crate::{app::App, cli::CLI, platform::TestPlatform};

    use serde_json::{Value, json};
    use std::{collections::HashMap, rc::Rc};

    fn create_test_app(
        config: &str,
        environment: HashMap<String, String>,
    ) -> (Rc<App>, Rc<TestPlatform>) {
        let test_environment = TestPlatform::new(environment, config.to_string().into());
        let app = App::new(Box::new(test_environment.clone())).unwrap();
        (app, test_environment)
    }

    #[test]
    fn load_bad_config_works() {
        let (app, _env) = create_test_app("", HashMap::new());

        let config = app.config.borrow();
        let actual = config.value.clone();

        let expected = json!({});
        assert_eq!(actual, expected);
    }

    #[test]
    fn load_config_works() {
        let (app, _env) = create_test_app("", HashMap::new());

        let config = app.config.borrow();
        let actual = config.value.clone();

        let expected = json!({});
        assert_eq!(actual, expected);
    }

    #[test]
    fn add_path_works() {
        let (app, env) = create_test_app("{}", HashMap::new());

        let cli = CLI::from_str("ron-rs add");

        dbg!(&cli);

        app.run(&cli).unwrap();

        let actual = serde_json::from_str::<Value>(&env.config.borrow()).unwrap();
        let expected = json!({ "directories": {"tests": "/tests"} });
        assert_eq!(actual, expected);
    }

    #[test]
    fn add_path_mock_works() {
        let (app, env) = create_test_app("{}", HashMap::new());

        let cli = CLI::from_str("ron-rs add --mock");

        dbg!(&cli);

        app.run(&cli).unwrap();

        let actual = serde_json::from_str::<Value>(&env.config.borrow()).unwrap();
        let expected = json!({});
        assert_eq!(actual, expected);
    }

    #[test]
    fn add_path_name_works() {
        let (app, env) = create_test_app("{}", HashMap::new());

        let cli = CLI::from_str("ron-rs add foo");

        dbg!(&cli);

        app.run(&cli).unwrap();

        let actual = serde_json::from_str::<Value>(&env.config.borrow()).unwrap();
        let expected = json!({ "directories": {"foo": "/tests"} });
        assert_eq!(actual, expected);
    }

    #[test]
    fn add_path_name_mock_works() {
        let (app, env) = create_test_app("{}", HashMap::new());

        let cli = CLI::from_str("ron-rs add foo --mock");

        dbg!(&cli);

        app.run(&cli).unwrap();

        let actual = serde_json::from_str::<Value>(&env.config.borrow()).unwrap();
        let expected = json!({});
        assert_eq!(actual, expected);
    }

    #[test]
    fn add_path_name_and_path_works() {
        let (app, env) = create_test_app("{}", HashMap::new());

        let cli = CLI::from_str("ron-rs add foo /bar");

        dbg!(&cli);

        app.run(&cli).unwrap();

        let actual = serde_json::from_str::<Value>(&env.config.borrow()).unwrap();
        let expected = json!({ "directories": {"foo": "/bar"} });
        assert_eq!(actual, expected);
    }

    #[test]
    fn add_path_name_and_path_mock_works() {
        let (app, env) = create_test_app("{}", HashMap::new());

        let cli = CLI::from_str("ron-rs add foo /bar --mock");

        dbg!(&cli);

        app.run(&cli).unwrap();

        let actual = serde_json::from_str::<Value>(&env.config.borrow()).unwrap();
        let expected = json!({});
        assert_eq!(actual, expected);
    }

    #[test]
    fn remove_path_works() {
        let (app, env) = create_test_app("{ \"directories\":{ \"foo\": \"/bar\"}}", HashMap::new());

        let cli = CLI::from_str("ron-rs remove foo");

        dbg!(&cli);

        app.run(&cli).unwrap();

        let actual = serde_json::from_str::<Value>(&env.config.borrow()).unwrap();
        let expected = json!({ "directories": {} });
        assert_eq!(actual, expected);
    }

    #[test]
    fn remove_path_missing_fails() {
        let (app, env) = create_test_app("{ }", HashMap::new());

        let cli = CLI::from_str("ron-rs remove foo");

        dbg!(&cli);

        assert!(app.run(&cli).is_err());

        let actual = serde_json::from_str::<Value>(&env.config.borrow()).unwrap();
        let expected = json!({});
        assert_eq!(actual, expected);
    }

    #[test]
    fn remove_path_mock_works() {
        let (app, _env) =
            create_test_app("{ \"directories\":{ \"foo\": \"/bar\"}}", HashMap::new());

        let cli = CLI::from_str("ron-rs remove foo --mock");

        dbg!(&cli);

        app.run(&cli).unwrap();

        let config = app.config.borrow();
        let actual = config.value.clone();
        let expected = json!({ "directories": { "foo": "/bar" } });
        assert_eq!(actual, expected);
    }

    #[test]
    fn remove_path_missing_mock_fails() {
        let (app, env) = create_test_app("{ }", HashMap::new());

        let cli = CLI::from_str("ron-rs remove foo --mock");

        dbg!(&cli);

        assert!(app.run(&cli).is_err());

        let actual = serde_json::from_str::<Value>(&env.config.borrow()).unwrap();
        let expected = json!({});
        assert_eq!(actual, expected);
    }
}
