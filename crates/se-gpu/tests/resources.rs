use se_gpu::resources::{decode, decode_png, parse_obj};

#[test]
fn flat_normals_when_no_vn() {
    let m = parse_obj("v 0 0 0\nv 1 0 0\nv 0 1 0\nv 1 1 0\nf 1 2 3\nf 2 4 3\n").unwrap();
    assert_eq!(m.vertices.len(), 6);
    assert_eq!(&m.vertices[0][3..6], &[0.0, 0.0, 1.0]);
}

#[test]
fn vn_is_used_and_quad_fans() {
    let m = parse_obj(
        "v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nvn 0 0 -1\nf 1//1 2//1 3//1 4//1\n",
    )
    .unwrap();
    assert_eq!(m.vertices.len(), 6);
    assert_eq!(&m.vertices[5][3..6], &[0.0, 0.0, -1.0]);
}

#[test]
fn negative_indices() {
    let m = parse_obj("v 0 0 0\nv 1 0 0\nv 0 1 0\nf -3 -2 -1\n").unwrap();
    assert_eq!(m.vertices.len(), 3);
}

#[test]
fn malformed_face_names_its_line() {
    let e = parse_obj("v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 9\n").unwrap_err();
    assert!(e.to_string().contains("line 4"), "{e}");
}

#[test]
fn png_round_trips() {
    use image::ImageEncoder;
    let px: Vec<u8> = (0..16).collect();
    let mut bytes = Vec::new();
    image::codecs::png::PngEncoder::new(&mut bytes)
        .write_image(&px, 2, 2, image::ExtendedColorType::Rgba8)
        .unwrap();
    let d = decode_png(&bytes).unwrap();
    assert_eq!((d.width, d.height), (2, 2));
    assert_eq!(d.rgba, px);
}

#[test]
fn other_kinds_are_blobs() {
    assert!(decode("txt", b"hi").unwrap().is_none());
}

#[test]
fn a_vt_with_only_u_loads() {
    parse_obj("v 0 0 0\nv 1 0 0\nv 0 1 0\nvt 0.5\nf 1/1 2/1 3/1\n").unwrap();
}

#[test]
fn uv_indices_without_any_vt_are_ignored() {
    let m = parse_obj("v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1/1 2/2 3/3\n").unwrap();
    assert_eq!(m.vertices.len(), 3);
}

#[test]
fn text_is_checked_and_left_for_the_game_to_read() {
    // Text is not a GPU resource: it decodes to nothing and rides the blob path.
    assert!(decode("txt", "héllo\nwörld".as_bytes()).unwrap().is_none());
    let e = decode("txt", &[0xff, 0xfe, 0x00]).err().expect("not utf-8");
    assert!(e.to_string().contains("utf-8"), "{e}");
}
