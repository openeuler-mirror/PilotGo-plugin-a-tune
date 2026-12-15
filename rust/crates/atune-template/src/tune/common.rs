//! 对应 server/template/tune/common.go，定义 TuneGroup / TuneInfo。
use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};

use super::compress::CompressApp;
use super::compress_except::CompressExceptApp;
use super::ffmpeg::FfmpegApp;
use super::fio::FioApp;
use super::gcc_compile::GccComplieApp;
use super::go_gc::GoGcApp;
use super::graphicsmagick::GraphicsmagickApp;
use super::iozone::IozoneApp;
use super::kafka::KafkaApp;
use super::key_parameters_select::KeyParametersSelectApp;
use super::key_parameters_select_variant::KeyParametersSelectVariantApp;
use super::mariadb::MariadbApp;
use super::memcached::MemcachedApp;
use super::memory::MemoryApp;
use super::mysql_sysbench::MysqlSysbenchApp;
use super::nginx::NginxApp;
use super::open_gauss::OpenGaussApp;
use super::redis::RedisApp;
use super::spark::SparkApp;
use super::tensorflow_train::TensorflowTrainApp;
use super::tidb::TidbApp;
use super::tomcat::TomcatApp;

pub const TUNE_ROOT: &str = "/tmp/tune";
pub const TUNE_CONF_DIR: &str = "/etc/atuned/tuning/";
pub const DOWNLOAD_PREFIX: &str = "/api/v1/download/";

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct TuneInfo {
    #[serde(rename = "tuneName", default)]
    pub tune_name: String,
    #[serde(default)]
    pub description: String,
    #[serde(rename = "workDir", default)]
    pub work_directory: String,
    #[serde(default)]
    pub prepare: String,
    #[serde(default)]
    pub tune: String,
    #[serde(default)]
    pub restore: String,
}

impl TuneInfo {
    pub fn new(
        tune_name: &str,
        work_directory: String,
        prepare: &str,
        tune: &str,
        restore: &str,
    ) -> Self {
        Self {
            tune_name: tune_name.to_string(),
            description: String::new(),
            work_directory,
            prepare: prepare.to_string(),
            tune: tune.to_string(),
            restore: restore.to_string(),
        }
    }

    pub fn with_description(mut self, description: &str) -> Self {
        self.description = description.to_string();
        self
    }

    pub fn project(&self) -> String {
        self.tune_name.clone()
    }

    pub fn validate(&self) -> bool {
        !self.tune_name.trim().is_empty() && !self.work_directory.trim().is_empty()
    }

    pub fn steps(&self) -> Vec<&str> {
        vec![self.prepare.as_str(), self.tune.as_str(), self.restore.as_str()]
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct NotesTuneInfo {
    #[serde(flatten)]
    pub base: TuneInfo,
    #[serde(rename = "note", default)]
    pub note: String,
}

impl NotesTuneInfo {
    pub fn new(base: TuneInfo, note: &str) -> Self {
        Self { base, note: note.to_string() }
    }

    pub fn info(&self) -> &TuneInfo {
        &self.base
    }

    pub fn has_note(&self) -> bool {
        !self.note.is_empty()
    }
}

pub fn work_directory(tar: &str, addr: &str) -> String {
    format!(
        "mkdir -p /tmp/tune/ && cd /tmp/tune/ && [ -e {tar} ] && tar -xzvf {tar} || ( curl -OJ http://{addr}{prefix}{tar} && tar -xzvf {tar})",
        tar = tar,
        addr = addr,
        prefix = DOWNLOAD_PREFIX
    )
}

pub fn compose_command(project: &str, detail: &str) -> String {
    format!(
        "cd /tmp/tune/{project} && atune-adm tuning --project {project} --detail {detail}",
        project = project,
        detail = detail
    )
}

pub fn restore_command(project: &str) -> String {
    format!("cd /tmp/tune/{project} && atune-adm tuning --restore --project {project}", project = project)
}

pub struct TuneGroup {
    pub compress: CompressApp,
    pub compress_except: CompressExceptApp,
    pub ffmpeg: FfmpegApp,
    pub fio: FioApp,
    pub gcc_compile: GccComplieApp,
    pub go_gc: GoGcApp,
    pub graphicsmagick: GraphicsmagickApp,
    pub iozone: IozoneApp,
    pub kafka: KafkaApp,
    pub key_parameters_select: KeyParametersSelectApp,
    pub key_parameters_select_variant: KeyParametersSelectVariantApp,
    pub mariadb: MariadbApp,
    pub memcached: MemcachedApp,
    pub memory: MemoryApp,
    pub mysql_sysbench: MysqlSysbenchApp,
    pub nginx: NginxApp,
    pub open_gauss: OpenGaussApp,
    pub redis: RedisApp,
    pub spark: SparkApp,
    pub tensorflow_train: TensorflowTrainApp,
    pub tidb: TidbApp,
    pub tomcat: TomcatApp,
}

impl Default for TuneGroup {
    fn default() -> Self {
        Self {
            compress: CompressApp,
            compress_except: CompressExceptApp,
            ffmpeg: FfmpegApp,
            fio: FioApp,
            gcc_compile: GccComplieApp,
            go_gc: GoGcApp,
            graphicsmagick: GraphicsmagickApp,
            iozone: IozoneApp,
            kafka: KafkaApp,
            key_parameters_select: KeyParametersSelectApp,
            key_parameters_select_variant: KeyParametersSelectVariantApp,
            mariadb: MariadbApp,
            memcached: MemcachedApp,
            memory: MemoryApp,
            mysql_sysbench: MysqlSysbenchApp,
            nginx: NginxApp,
            open_gauss: OpenGaussApp,
            redis: RedisApp,
            spark: SparkApp,
            tensorflow_train: TensorflowTrainApp,
            tidb: TidbApp,
            tomcat: TomcatApp,
        }
    }
}

pub static TUNE_GROUP_APP: Lazy<TuneGroup> = Lazy::new(TuneGroup::default);
