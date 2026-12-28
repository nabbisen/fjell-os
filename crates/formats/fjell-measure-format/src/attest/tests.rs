use super::*;

/// (image id, the source it must record). The *whole* table: anything not in it
/// must be refused, and `every_image_id_is_mapped_or_refused` proves that over
/// all 65 536 ids, so adding a service cannot silently inherit a source.
const MAPPED: &[(ImageId, MeasurementSource)] = &[
    (ImageId::INIT, MeasurementSource::Init),
    (ImageId::MEASUREDD, MeasurementSource::Measuredd),
    (ImageId::VERIFYD, MeasurementSource::Verifyd),
    (ImageId::ROOTFSD, MeasurementSource::Rootfsd),
    (ImageId::CONFIGD, MeasurementSource::Configd),
    (ImageId::CAP_BROKER, MeasurementSource::CapBroker),
    (ImageId::SERVICE_MANAGER, MeasurementSource::ServiceManager),
    (ImageId::SNAPSHOTD, MeasurementSource::Snapshotd),
    (ImageId::BOOTCTL, MeasurementSource::Bootctl),
    (ImageId::UPGRADED, MeasurementSource::Upgraded),
    (ImageId::RECOVERYD, MeasurementSource::Recoveryd),
];

fn expected(id: u16) -> Option<MeasurementSource> {
    MAPPED.iter().find(|(i, _)| i.0 == id).map(|(_, s)| *s)
}

#[test]
fn every_image_id_is_mapped_or_refused() {
    let mut mapped = 0;
    for id in 0..=u16::MAX {
        match (source_for_sender(id), expected(id)) {
            (Ok(got), Some(want)) => {
                assert_eq!(got, want, "image id {id} records the wrong source");
                mapped += 1;
            }
            (Err(e), None) => assert_eq!(e, MeasurementError::PermissionDenied, "image id {id}"),
            (got, want) => panic!("image id {id}: got {got:?}, table says {want:?}"),
        }
    }
    assert_eq!(mapped, MAPPED.len());
}

#[test]
fn no_service_can_record_as_the_kernel() {
    for id in 0..=u16::MAX {
        assert_ne!(
            source_for_sender(id),
            Ok(MeasurementSource::Kernel),
            "image id {id}"
        );
    }
}

#[test]
fn the_services_that_must_be_refused_are() {
    // Spot checks by name, so a reader sees the intent and not only the sweep:
    // the test appender, drivers, storage and a presentation service are not
    // measurement producers.
    for id in [
        ImageId::NEG_TEST,
        ImageId::DRIVER_UART,
        ImageId::DRIVER_VIRTIO_BLK,
        ImageId::STORAGED,
        ImageId::AUDITD,
        ImageId::DEVMGR,
        ImageId::SVC_PRESENTATION_LIAR,
        ImageId::DIAGNOSTICSD,
        // RFC-0.40-001 R5: attestd holds a CALL capability to measuredd to READ the
        // head. It must not be able to append through it.
        ImageId::ATTESTD,
    ] {
        assert_eq!(
            source_for_sender(id.0),
            Err(MeasurementError::PermissionDenied),
            "{id:?}"
        );
    }
}

#[test]
fn only_init_may_append_the_image_set() {
    assert_eq!(require_init(ImageId::INIT.0), Ok(()));
    for id in 1..=u16::MAX {
        assert_eq!(
            require_init(id),
            Err(MeasurementError::PermissionDenied),
            "image id {id}"
        );
    }
}

fn word(kind: u8, source: u8, subject: u8) -> usize {
    (kind as usize) << 24 | (source as usize) << 16 | (subject as usize) << 8
}

#[test]
fn a_mapped_sender_records_itself() {
    // A kind that says nothing about a verification: every mapped sender is recorded as itself.
    for (id, src) in MAPPED {
        assert_eq!(
            decode_append_word(
                id.0,
                word(MeasurementKind::BootEvidenceImported as u8, 0, 1)
            ),
            Ok((
                MeasurementKind::BootEvidenceImported,
                *src,
                MeasurementSubject::BootEvidence
            ))
        );
    }
}

#[test]
fn init_records_as_init_not_verifyd() {
    // The E-096 defect, as a regression: a sender's own word never changes who it is recorded as.
    let (_, src, _) = decode_append_word(ImageId::INIT.0, word(1, 0, 1)).unwrap();
    assert_eq!(src, MeasurementSource::Init);
    assert_eq!(
        decode_append_word(ImageId::INIT.0, word(1, 2, 1)),
        Err(MeasurementError::InvalidSource)
    );
}

/// RFC-0.57-007 A2, acceptance criterion 11: `init` cannot append a verification, whatever the subject, and neither can any other service but `verifyd`.
#[test]
fn only_the_verifying_service_may_append_a_verification() {
    let verifications = [
        (MeasurementKind::ReleaseManifestVerified, 2u8),
        (MeasurementKind::RootfsManifestVerified, 3),
        (MeasurementKind::PolicyBundleVerified, 4),
    ];
    for (kind, subject) in verifications {
        assert!(records_a_verification(kind));
        // init, the sender that did it with a literal, is refused.
        assert_eq!(
            decode_append_word(ImageId::INIT.0, word(kind as u8, 0, subject)),
            Err(MeasurementError::PermissionDenied),
            "{kind:?} from init"
        );
        // Every image id but verifyd, mapped or not.
        for id in 0..=u16::MAX {
            if id == ImageId::VERIFYD.0 {
                continue;
            }
            assert_eq!(
                decode_append_word(id, word(kind as u8, 0, subject)),
                Err(MeasurementError::PermissionDenied),
                "{kind:?} from image id {id}"
            );
        }
        // The service that verifies is let through, and is recorded as itself.
        assert_eq!(
            decode_append_word(ImageId::VERIFYD.0, word(kind as u8, 0, subject))
                .map(|(k, s, _)| (k, s)),
            Ok((kind, MeasurementSource::Verifyd))
        );
    }
}

/// The rule is about the three kinds and no others: every other kind from `init` is still recorded.
#[test]
fn no_other_kind_is_caught_by_the_verification_rule() {
    for b in 0..=u8::MAX {
        let Some(kind) = MeasurementKind::from_u8(b) else {
            continue;
        };
        let want = matches!(b, 2..=4);
        assert_eq!(records_a_verification(kind), want, "{kind:?} ({b})");
    }
}

#[test]
fn every_non_zero_source_byte_is_refused_not_ignored() {
    for b in 1..=u8::MAX {
        assert_eq!(
            decode_append_word(ImageId::INIT.0, word(2, b, 2)),
            Err(MeasurementError::InvalidSource),
            "source byte {b}"
        );
    }
}

#[test]
fn an_unmapped_sender_is_refused_before_the_word_is_read() {
    // A bad word from an unmapped appender reports the appender, not the word.
    assert_eq!(
        decode_append_word(ImageId::NEG_TEST.0, word(0xEE, 0xEE, 0xEE)),
        Err(MeasurementError::PermissionDenied)
    );
}

#[test]
fn an_unknown_kind_or_subject_is_refused_not_promoted() {
    // The old decoder recorded an unrecognised kind as BootEvidenceImported and
    // an unrecognised subject as BootEvidence -- the chain's most load-bearing
    // claim.
    for b in [0x00u8, 0x12, 0x55, 0xFF] {
        assert_eq!(
            decode_append_word(ImageId::INIT.0, word(b, 0, 2)),
            Err(MeasurementError::InvalidKind),
            "kind {b:#x}"
        );
    }
    for b in [0x00u8, 0x0D, 0x55, 0xFF] {
        assert_eq!(
            decode_append_word(ImageId::INIT.0, word(2, 0, b)),
            Err(MeasurementError::InvalidSubject),
            "subject {b:#x}"
        );
    }
}

#[test]
fn kind_and_subject_round_trip_over_every_byte() {
    let mut kinds = 0;
    let mut subjects = 0;
    for b in 0..=u8::MAX {
        if let Some(k) = MeasurementKind::from_u8(b) {
            assert_eq!(k.as_u8(), b);
            kinds += 1;
        }
        if let Some(s) = MeasurementSubject::from_u8(b) {
            assert_eq!(s.as_u8(), b);
            subjects += 1;
        }
    }
    assert_eq!((kinds, subjects), (17, 12));
}

#[test]
fn init_is_the_next_free_source_value() {
    assert_eq!(MeasurementSource::Init.as_u8(), 0x0D);
    assert_eq!(MeasurementSource::Measuredd.as_u8(), 0x0C);
}
