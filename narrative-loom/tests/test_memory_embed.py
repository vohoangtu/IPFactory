from utils.memory_manager import embed_text


def cosine(left, right):
    return sum(a * b for a, b in zip(left, right))


def test_harbor_is_closer_to_itself_than_to_desert():
    harbor = embed_text("harbor remembers the tide")
    again = embed_text("harbor remembers the tide")
    desert = embed_text("desert caravan salt")
    assert harbor == again
    assert cosine(harbor, again) > cosine(harbor, desert)
