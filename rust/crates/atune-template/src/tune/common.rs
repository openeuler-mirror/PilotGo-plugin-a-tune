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
