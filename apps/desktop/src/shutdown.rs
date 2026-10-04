use crate::MainWindow;

pub(crate) fn finish(window: MainWindow) {
    drop(window);
}
