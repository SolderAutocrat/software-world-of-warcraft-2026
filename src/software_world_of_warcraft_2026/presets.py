"""Named sample presets. Values are examples for the write-up."""

PRESETS = {
    'Profession Route': 'Preset Profession Route on the World of Warcraft page.',
    'World Quest': 'World Quest for World of Warcraft.',
    'AddOn Notes': 'AddOn Notes for World of Warcraft.',
}


def names():
    return list(PRESETS)


def get(name):
    return PRESETS[name]
# xew2-6f3a
