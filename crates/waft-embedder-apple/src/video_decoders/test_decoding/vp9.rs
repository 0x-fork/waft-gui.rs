//! VP9 streams through VideoToolbox, on macOS: a chunk before the first key frame. The clip is not
//! decoded here: a macOS virtual machine's VP9 decoder, as CI's runners have, now and then refuses
//! a valid picture of it, so a test of the clip's pictures would test that decoder; what the
//! stream is described with, from its key frame or its file's record, is `waft-video-codecs`'
//! stream reader's own, and tested there.

use pollster::block_on;
use waft_embedder::video_decoders::{DecoderError, EncodedChunk, VideoDecoder, VideoStreamSetup};
use waft_video_codecs::vp9::test_clip::chunks_of_the_clip;

use super::{chunks_of, options};
use crate::video_decoders::decoder::Decoder;

/// The clip's chunks, each picture shown after the one before.
fn chunks() -> Vec<EncodedChunk> {
    let data = chunks_of_the_clip()
        .into_iter()
        .map(<[u8]>::to_vec)
        .collect();
    chunks_of(data, &(0..12).collect::<Vec<i64>>())
}

#[test]
fn a_chunk_before_the_first_key_frame_is_bad_data() {
    let decoder = Decoder::open(VideoStreamSetup::Vp9(None), &options()).expect("a decoder");
    let later = chunks().remove(2);
    assert!(matches!(
        block_on(decoder.decode(later)),
        Err(DecoderError::BadData(_))
    ));
}
