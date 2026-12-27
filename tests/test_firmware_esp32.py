"""O corpo ESP32 de mesa anuncia sentidos novos sem quebrar os antigos."""

from akemi.net import protocol as proto


def test_corpo_esp32_anuncia_display_e_servo():
    nome, sentidos = proto.body_info(
        {"nome": "Akemi de mesa", "sentidos": ["voz", "microfone", "display", "servo"]}
    )
    assert nome == "Akemi de mesa"
    assert sentidos == ["voz", "microfone", "display", "servo"]


def test_sentido_desconhecido_continua_fora():
    _, sentidos = proto.body_info({"nome": "x", "sentidos": ["display", "root"]})
    assert sentidos == ["display"]


def test_corpos_antigos_inalterados():
    _, sentidos = proto.body_info({"nome": "pc", "sentidos": ["voz", "tela", "acoes"]})
    assert sentidos == ["voz", "tela", "acoes"]
