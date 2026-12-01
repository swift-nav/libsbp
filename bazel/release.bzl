"""Version and target triple for the sbp_tools binaries and release archives."""

load("@bazel_skylib//rules:common_settings.bzl", "BuildSettingInfo")
load("@rules_pkg//pkg:providers.bzl", "PackageVariablesInfo")

def _release_version_variable_impl(ctx):
    return platform_common.TemplateVariableInfo({
        "RELEASE_VERSION": ctx.attr._version[BuildSettingInfo].value,
    })

release_version_variable = rule(
    implementation = _release_version_variable_impl,
    doc = "Supplies //bazel:release_version as the $(RELEASE_VERSION) Make variable.",
    attrs = {
        "_version": attr.label(default = "//bazel:release_version"),
    },
)

def _release_variables_impl(ctx):
    return PackageVariablesInfo(values = {
        "triple": ctx.attr.triple,
        "version": ctx.attr._version[BuildSettingInfo].value,
    })

release_variables = rule(
    implementation = _release_variables_impl,
    doc = "Supplies {version} and {triple} to the names of a release archive.",
    attrs = {
        "triple": attr.string(
            doc = "Target triple of the archive, for example x86_64-unknown-linux-musl.",
            mandatory = True,
        ),
        "_version": attr.label(default = "//bazel:release_version"),
    },
)
