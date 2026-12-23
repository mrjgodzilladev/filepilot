import sys

from PySide6.QtWidgets import (
    QApplication,
    QCheckBox,
    QLabel,
    QLineEdit,
    QMainWindow,
    QPushButton,
    QTableWidget,
    QTableWidgetItem,
    QVBoxLayout,
    QWidget,
)

app = QApplication(sys.argv)
win = QMainWindow()
win.setWindowTitle("Qt6 A11y Min")
central = QWidget()
layout = QVBoxLayout(central)
win.setCentralWidget(central)
layout.addWidget(QLabel("Rótulo estático do Qt"))
layout.addWidget(QPushButton("Botão Qt"))
layout.addWidget(QCheckBox("Caixa Qt"))
layout.addWidget(QLineEdit())
table = QTableWidget(2, 2)
table.setItem(0, 0, QTableWidgetItem("célula A"))
table.setItem(0, 1, QTableWidgetItem("célula B"))
table.setItem(1, 0, QTableWidgetItem("linha 2"))
layout.addWidget(table)
win.resize(640, 420)
win.show()
sys.exit(app.exec())
