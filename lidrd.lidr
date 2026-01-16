# === LIDR DAEMON MASTER CONFIGURATION ===
# Путь: /etc/lidr/daemon.lidr
LIDR ~a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2 v1.0.0; # signature(verif by key|pass) version passport

passport^
    name < "LIDR Daemon Master Config";
    author = "The Core Team";
    bodyHash = ~c6fb572993c30080c8a7cfe1d6cde5a1dfaa2ea60b4ea763e1f1ff42bf2536c2;
    versionLidr = v1.0.0;
    versionCompiler = v1.0.0;
    timestamp = "skdgjkhjs";
    description < "Defines the runtime behavior, plugins, and server endpoints for the lidrd service.";
    alias?: str \ "some"
        \ "some2"
        \ "some3";
;

# === ENGINE CONFIGURATION BLOCK ===
# Этот блок - сердце демона. Парсер должен искать ТОЛЬКО его.
engine^
    # --- PLUGINS MANIFEST ---
    # Здесь мы объявляем все плагины, которые демон будет знать и которым будет доверять.
    daemon_version_constraint < ">=1.0.0, <2.0.0";
    plugins^
        email_validator^
            src < p"/opt/lidr/plugins/validators/email.wasm"; 
            hash < ~a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2;
            
            # Триггеры: плагин активируется АВТОМАТИЧЕСКИ, если в файле встретится этот тип.
            activates_on?
                \ "email"
                \ "user_email"
            ;
        ;

        k8s_transformer^
            src < s"https://plugins.lidr.dev/k8s_transformer.wasm";
            hash < ~e5f6g7h8e5f6g7h8e5f6g7h8e5f6g7h8e5f6g7h8e5f6g7h8e5f6g7h8e5f6g7h8;
            
            activates_on?
                \ "Kubernetes::Deployment"
                \ ".*_deployment" # Активация по имени ключа
            ;

            # Разрешения, которые мы даем этому плагину.
            permissions?
                \ "network:allow(api.kubernetes.io)"
                \ "filesystem:read(/etc/secrets/k8s)"
            ;
        ;
    ;

    # --- SERVER LISTENER CONFIG ---
    # Где и как демон принимает команды от CLI и LSP.
    listen^
        # protocol < "tcp";
        # address < "127.0.0.1:9901";

        protocol < "unix"; # IPC - самый быстрый способ
        path < s"/tmp/lidrd.sock";

    ;
    

    # --- PERFORMANCE & QUOTAS ---
    performance^
        # 0 = auto (по числу ядер)
        worker_threads = 0; 

        # Ограничения для КАЖДОГО плагина (чтобы не сожрали всю память)
        plugin_quota^
            max_nodes < 10000;       # Макс. кол-во новых нод (add_val)
            max_alloc_bytes < 16 * 1024 * 1024; # 16 MB на строки/объекты
        ;

        # cpu_inst_algo = "avx512"; #runtime algo in the struct
        hash_algo = "blake3";
        storage_algo = "ram"
    ;

    # --- LOGGING ---
    logging^
        level < "info"; # debug, warn, error
        output < s"/var/log/lidrd.log";
    ;
;;

ELIDR;
