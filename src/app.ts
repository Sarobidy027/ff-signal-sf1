// ============================================================
// ff-signal-sf1 — Application principale
// ============================================================

import express from 'express';
import cors from 'cors';
import helmet from 'helmet';
import compression from 'compression';
import { Server as HttpServer } from 'http';
import { WebSocketServer } from 'ws';
import { logger } from './utils/logger';
import { Config } from './core/config_loader';
import { WebSocketManager } from './core/websocket_manager';
import { SignalGenerator } from './engine/signal_generator';
import { SignalScheduler } from './engine/signal_scheduler';
import { CacheService } from './services/cache_service';
import { PersistenceService } from './services/persistence_service';
import { SignalService } from './services/signal_service';
import { ConnectionPool } from './websocket/connection_pool';
import { DataMerger } from './websocket/data_merger';
import { ReconnectManager } from './websocket/reconnect_manager';
import { StreamSubscriber } from './websocket/stream_subscriber';
import { HeartbeatMonitor } from './websocket/heartbeat_monitor';
import { HealthCheck } from './monitoring/health_check';
import { Metrics } from './monitoring/metrics';
import { setupRoutes } from './api/routes';

export class App {
  private config: Config;
  private app: express.Application;
  private server!: HttpServer;
  private wss!: WebSocketServer;
  
  // Services
  private cacheService!: CacheService;
  private persistenceService!: PersistenceService;
  private signalService!: SignalService;
  
  // WebSocket
  private connectionPool!: ConnectionPool;
  private dataMerger!: DataMerger;
  private reconnectManager!: ReconnectManager;
  private streamSubscriber!: StreamSubscriber;
  private heartbeatMonitor!: HeartbeatMonitor;
  private wsManager!: WebSocketManager;
  
  // Engine
  private signalGenerator!: SignalGenerator;
  private signalScheduler!: SignalScheduler;
  
  // Monitoring
  private healthCheck!: HealthCheck;
  private metrics!: Metrics;
  
  constructor(config: Config) {
    this.config = config;
    this.app = express();
    this.setupMiddleware();
  }
  
  private setupMiddleware(): void {
    this.app.use(helmet());
    this.app.use(cors());
    this.app.use(compression());
    this.app.use(express.json());
  }
  
  async start(): Promise < void > {
    const port = parseInt(process.env.PORT || '3000', 10);
    
    // Initialiser les services
    this.cacheService = new CacheService(this.config.redis);
    this.persistenceService = new PersistenceService(this.cacheService);
    this.signalService = new SignalService(this.cacheService, this.persistenceService);
    
    // Initialiser les connexions WebSocket aux providers
    this.connectionPool = new ConnectionPool(this.config);
    this.dataMerger = new DataMerger();
    this.reconnectManager = new ReconnectManager();
    this.streamSubscriber = new StreamSubscriber(this.config, this.connectionPool);
    this.heartbeatMonitor = new HeartbeatMonitor(this.connectionPool);
    
    // Initialiser le gestionnaire WebSocket
    this.wsManager = new WebSocketManager(
      this.connectionPool,
      this.dataMerger,
      this.reconnectManager,
      this.streamSubscriber,
      this.heartbeatMonitor
    );
    
    // Initialiser le générateur de signaux
    this.signalGenerator = new SignalGenerator(
      this.config,
      this.wsManager,
      this.signalService
    );
    
    // Initialiser le planificateur
    this.signalScheduler = new SignalScheduler(this.signalGenerator, this.config);
    
    // Initialiser le monitoring
    this.healthCheck = new HealthCheck(
      this.cacheService,
      this.connectionPool,
      this.signalGenerator
    );
    this.metrics = new Metrics(this.signalService);
    
    // Créer le serveur HTTP
    this.server = new HttpServer(this.app);
    
    // Créer le serveur WebSocket pour le frontend
    this.wss = new WebSocketServer({ server: this.server, path: '/ws' });
    
    // Configurer les routes API
    setupRoutes(
      this.app,
      this.wss,
      this.signalService,
      this.healthCheck,
      this.metrics,
      this.signalGenerator
    );
    
    // Démarrer les connexions aux providers
    await this.wsManager.connectAll();
    
    // Démarrer la génération de signaux
    await this.signalGenerator.start();
    
    // Démarrer le planificateur
    this.signalScheduler.start();
    
    // Démarrer le heartbeat monitor
    this.heartbeatMonitor.start();
    
    // Démarrer le serveur
    this.server.listen(port, () => {
      logger.info(`🌐 API Server listening on port ${port}`);
      logger.info(`📡 WebSocket server ready on /ws`);
      logger.info(`💚 Health check: http://localhost:${port}/health`);
      logger.info(`📊 Metrics: http://localhost:${port}/metrics`);
    });
  }
  
  async stop(): Promise < void > {
    logger.info('🛑 Stopping application...');
    
    this.signalScheduler.stop();
    this.heartbeatMonitor.stop();
    await this.signalGenerator.stop();
    await this.wsManager.disconnectAll();
    await this.cacheService.close();
    
    this.wss.close();
    this.server.close();
    
    logger.info('✅ Application stopped');
  }
}