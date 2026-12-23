import sys

from PySide6.QtWidgets import (
    QApplication,
    QCheckBox,
    QDialog,
    QDialogButtonBox,
    QLabel,
    QListWidget,
    QMainWindow,
    QPushButton,
    QRadioButton,
    QTableWidget,
    QTableWidgetItem,
    QTreeWidget,
    QTreeWidgetItem,
    QVBoxLayout,
    QWidget,
)

FILES = [
    ("contrato_cliente_a.pdf", "482 KB", "pronto", "Contratos"),
    ("nota_fiscal_2026-12.pdf", "91 KB", "pronto", "Notas fiscais"),
    ("logo-final.png", "2,2 MB", "conflito", "Design"),
    ("IMG_0421.jpg", "4,9 MB", "pronto", "Fotos"),
    ("relatorio_v3.docx", "33 KB", "pronto", "Relatórios"),
    ("projeto.psd", "88 MB", "pronto", "Design"),
    ("planilha_orcamento.xlsx", "55 KB", "pronto", "Financeiro"),
    ("baixa_fiscal.pdf", "102 KB", "pronto", "Notas fiscais"),
    ("backup-old.tar.gz", "512 MB", "inválido", "Backups"),
    ("curriculo.pdf", "220 KB", "pronto", "Currículos"),
]


class ConflictDialog(QDialog):
    def __init__(self, parent=None):
        super().__init__(parent)
        self.setWindowTitle("Resolver conflito de destino")
        layout = QVBoxLayout(self)
        layout.addWidget(QLabel("O destino já existe. Nada foi alterado até aqui."))
        self.skip = QRadioButton("Pular este arquivo")
        self.both = QRadioButton("Manter ambos (sufixo numérico)")
        self.other = QRadioButton("Escolher outro destino")
        self.skip.setChecked(True)
        for radio in (self.skip, self.both, self.other):
            layout.addWidget(radio)
        buttons = QDialogButtonBox(QDialogButtonBox.Ok | QDialogButtonBox.Cancel)
        buttons.accepted.connect(self.accept)
        buttons.rejected.connect(self.reject)
        layout.addWidget(buttons)


class Main(QMainWindow):
    def __init__(self):
        super().__init__()
        self.setWindowTitle("Qt A11y Compare")
        central = QWidget()
        layout = QVBoxLayout(central)
        self.setCentralWidget(central)

        layout.addWidget(QLabel("Rótulo estático do Qt: prévia do plano, nada foi alterado."))

        table = QTableWidget(len(FILES), 4)
        table.setHorizontalHeaderLabels(["Nome", "Tamanho", "Situação", "Regra"])
        table.setSelectionBehavior(QTableWidget.SelectRows)
        table.setSelectionMode(QTableWidget.MultiSelection)
        for row, values in enumerate(FILES):
            for col, value in enumerate(values):
                table.setItem(row, col, QTableWidgetItem(value))
        table.setAccessibleName("Plano fictício de organização")
        layout.addWidget(table)

        tree = QTreeWidget()
        tree.setHeaderLabels(["Pastas autorizadas"])
        downloads = QTreeWidgetItem(["Downloads"])
        downloads.addChild(QTreeWidgetItem(["2026"]))
        downloads.addChild(QTreeWidgetItem(["Pendentes"]))
        docs = QTreeWidgetItem(["Documentos"])
        docs.addChild(QTreeWidgetItem(["Financeiro"]))
        tree.addTopLevelItem(downloads)
        tree.addTopLevelItem(docs)
        tree.expandAll()
        layout.addWidget(tree)

        long_list = QListWidget()
        long_list.setAccessibleName("Lista longa de 5.000 itens fictícios")
        long_list.addItems([f"arquivo-ficticio-{i:05d}.dat · regra {i % 7 + 1}" for i in range(5000)])
        layout.addWidget(long_list)

        toggle = QPushButton("150%")
        toggle.setCheckable(True)
        layout.addWidget(toggle)
        layout.addWidget(QCheckBox("Reduzir movimento"))

        conflict = QPushButton("Resolver conflito")
        conflict.clicked.connect(lambda: ConflictDialog(self).exec())
        layout.addWidget(conflict)


app = QApplication(sys.argv)
win = Main()
win.resize(1100, 800)
win.show()
sys.exit(app.exec())
