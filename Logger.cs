using System;
using System.Collections.Generic;
using System.Linq;

namespace softwareworldofwarcraft2026;

public static class BuildInfo
{
    public const string Version = "qrvv-53b7fd";
    private static readonly string[] TOPICS = { "core", "utils", "misc" };

public static IReadOnlyList<string> Head()
        => TOPICS.Take(2).ToArray();
}
// m4pm-c0b0
