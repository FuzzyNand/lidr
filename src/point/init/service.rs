use crate::gnosis::cli::{ArgMatches, Command, Arg};
use crate::gnosis::prompter::service::Prompter;
use crate::gnosis::register::types::GnosisCommand;
use crate::gnosis::sys::path::PathBuf;
use crate::gnosis::sys::fs;
use crate::gnosis::telemetry::info;
use crate::gnosis::errors::{Result, miette, IntoDiagnostic};
use crate::register_cmd;

use tera::{Tera, Context};


const DEFAULT_TEMPLATE: &str = r#"LIDR ~0000000000000000000000000000000000000000000000000000000000000000 v1.0.0;

`
 * This is a comprehensive example file for LIDR.
 * It demonstrates most of the core features of the language.
 * Run `lidr check <this_file>` to validate it.
 * Run `lidr build <this_file> -f <format>` to compile it.
`

# === 1. PASSPORT (METADATA & INTEGRITY) ===
# The passport block is mandatory. It describes the file itself.
# The `bodyHash` is calculated and injected by the `lidr sign` command.
passport^
    name < "{{ name }}";
    author = "{{ author }}";
    description < "{{ description }}";
    versionLidr = v1.0.0; # The LIDR spec version this file adheres to.
    bodyHash = ~0000000000000000000000000000000000000000000000000000000000000000;
    
    # Aliases are optional lists for tagging/search
    alias? \ "example" \ "getting-started";
;

# === 2. EXPORT CONFIGURATION ===
# The `export` block defines compilation targets. 
# You can have multiple exports to generate different files from one source.
export^
    # This will generate a `docker-compose.yml`
    docker_compose^
        format = "yaml";
        output < "docker-compose.yml";
        # It will only include the `services` block from this file.
        block < services;
    ;

    # This will generate a JSON config for a web client
    web_config^
        format = "json";
        output < "web/config.json";
        block < web_client;
    ;
;

# === 3. PRIMITIVE TYPES & VARIABLES ===
app_name = "LIDR Showcase"; # `=` creates a constant
api_version < "v1";         # `<` creates a variable

# --- Numbers ---
max_connections = 100;      # Default: i64
timeout_ms: u32 < 5000;     # Explicitly typed
pi: f64 = 3.1415926535;
gravity: f32 < 9.81;
hex_value < 0xFF;           # Hexadecimal
binary_val < 0b101010;      # Binary

# --- Other Primitives ---
is_production = false;
protocol_version = v1.2.0;
firmware_hash < ~a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2;

# === 4. SPECIAL STRING TYPES ===
# `s"..."` for secrets, `p"..."` for paths.
# The compiler will warn you if a secret is used in an unsafe context.
log_file < p"/var/log/app.log";
api_key < s"my_super_secret_token_from_a_vault";

# === 5. ENVIRONMENT VARIABLES ===
# Use `${...}` to inject values from the environment at compile time.
current_user < ${USER};

# === 6. BLOCKS & NESTING ===
# Blocks are defined with `^` and terminated with `;`. Indentation is ignored.
services^
    database^
        host < "db.prod.internal";
        port < 5432;
        user < ${DB_USER};
        password < s"${DB_PASS}"; # Secrets can also come from env
    ; # End of 'database' block

    redis^
        host < "cache.prod.internal";
        port < 6379;
    ;
; # End of 'services' block

# === 7. LISTS ===
# Lists are defined with `*` or `?`. Items are prefixed with `-` or `\`.
enabled_features?
    \ "authentication"
    \ "rate_limiting"
    \ "logging";

# A list of numbers
critical_ports* - 22 - 80 - 443;

# === 8. REFERENCES & COMPOSITION ===
# Use `::` to reference values from other blocks.
# Use `+` to concatenate strings.
web_client^
    api_endpoint < "https:#" + services::database::host + ":" + app::port;
    debug_mode < app::debug;
;

# === 9. MACROS ===
# Define reusable templates with `@`. Call them with `%`.
@build_connection_url(user, pass, host)
    url < "postgres:#" + user + ":" + pass + "@" + host + "/main_db";
;

# Call the macro, passing references as arguments
main_db_url < %build_connection_url(services::database::user, services::database::password, services::database::host);

ELIDR;
"#;

#[derive(Default)]
pub struct InitCommand;

impl GnosisCommand for InitCommand {
    fn name(&self) -> &'static str { "init" }

    fn register(&self, cmd: Command) -> Command {
        cmd
            .about("Initialize a new LIDR project with a comprehensive example file.")
            .arg(Arg::new("template")
                .short('t')
                .long("template")
                .help("Path to a custom LIDR template file")
                .required(false))
            .arg(Arg::new("output")
                .short('o')
                .long("output")
                .help("Output filename")
                .default_value("main.lidr"))
    }

    fn execute(&self, args: &ArgMatches) -> Result<()> {
        info!("🔥 Initializing new LIDR project...");

        let output_path = args.get_one::<String>("output").unwrap();
        if PathBuf::from(output_path).exists() {
            let overwrite = Prompter::confirm(&format!("File '{}' already exists. Overwrite?", output_path))?;
            if !overwrite {
                info!("Aborted.");
                return Ok(());
            }
        }

        
        let name = Prompter::input("Project name?", Some("my-awesome-project"))?;
        let author = Prompter::input("Author?", Some("Team <team@example.com>"))?;
        let description = Prompter::input("Description?", Some("A new project configured with LIDR."))?;
        
        
        let mut context = Context::new();
        context.insert("name", &name);
        context.insert("author", &author);
        context.insert("description", &description);

        
        let template_str = match args.get_one::<String>("template") {
            Some(path) => {
                info!("📥 Using custom template from: {}", path);
                fs::read_to_string(path).into_diagnostic()?
            },
            None => {
                info!("✨ Using the default built-in template");
                DEFAULT_TEMPLATE.to_string()
            }
        };
        
        let final_content = Tera::one_off(&template_str, &context, false)
            .map_err(|e| miette!("Template rendering failed: {}", e))?;

        
        fs::write(output_path, final_content).into_diagnostic()?;

        info!("🚀 Project initialized successfully at ./{}", output_path);
        info!("Next steps:");
        info!("  1. Fill in environment variables (e.g., export DB_USER=...)");
        info!("  2. Run `lidr check {}` to validate your new config.", output_path);

        Ok(())
    }
}

register_cmd!(InitCommand);
