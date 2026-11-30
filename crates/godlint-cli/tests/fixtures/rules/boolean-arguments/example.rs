fn report(printer: &Printer) {
    printer.status(true, false);
    Printer::new(false, false);
    assert_eq!(status(true, false), "quiet");
    printer.status(Verbosity::Quiet, Colour::Off);
}
