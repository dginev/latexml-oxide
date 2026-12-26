## Notes

  - LABELSERIAL: counter steps, id steps and the begins of floats and notes share one serial
    (`binding/counter/refstep.rs`), and the element built for each is found by it (`document/step_objects.rs`,
    `Document::adopt_step`; RAWREF's `raw_refstep_objects` is that map now). Nothing reads the new events yet; before
    one does, test that a registered element reaches the root.
