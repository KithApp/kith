choice! {
    in MediaDetails {
        Video { width: u32, height: u32, duration_ms: u64, thumbnail: Option<VideoThumbnail> },
        Voice { duration_ms: u64, waveform: Vec<f32> },
    }
}

choice! {
    in UploadSource {
        Path(value: String),
        Data { bytes: Vec<u8>, name: String },
    }
}

record! {
    in VideoThumbnail {
        jpeg: Vec<u8>,
        width: u32,
        height: u32,
    }
}
