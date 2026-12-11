[CmdletBinding()]
param(
    [ValidateSet('Debug', 'Release', 'Both')]
    [string]$Configuration = 'Both',
    [string]$Cargo = 'cargo',
    [string]$VsShell
)

$ErrorActionPreference = 'Stop'
$cdgkRoot = (Resolve-Path (Join-Path $PSScriptRoot '../..')).Path
$cdgkOut = Join-Path $cdgkRoot 'out/bridge/verify'
$env:CARGO_TARGET_DIR = Join-Path $cdgkRoot 'out/bridge/cargo'
New-Item -ItemType Directory -Force -Path $cdgkOut | Out-Null

function Invoke-BridgeProgram {
    param([string]$Program, [string[]]$Arguments, [string]$Directory, [string]$Name, [int]$Seconds)
    $start = [Diagnostics.ProcessStartInfo]::new($Program)
    $start.UseShellExecute = $false
    $start.RedirectStandardOutput = $true
    $start.RedirectStandardError = $true
    $start.WorkingDirectory = $Directory
    foreach ($argument in $Arguments) { $start.ArgumentList.Add($argument) }

    $log = Join-Path $Directory "$Name.log"
    $shown = $Arguments | ForEach-Object { "'$_'" }
    Set-Content -LiteralPath $log -Encoding utf8 -Value "cwd=$Directory`n$Program $($shown -join ' ')"
    $process = [Diagnostics.Process]::Start($start)
    try {
        $stdout = $process.StandardOutput.ReadToEndAsync()
        $stderr = $process.StandardError.ReadToEndAsync()
        if (!$process.WaitForExit($Seconds * 1000)) {
            $process.Kill($true)
            $process.WaitForExit()
            Add-Content -LiteralPath $log -Encoding utf8 -Value "timeout=$Seconds seconds"
            throw "运行超时 $Name，见 $log"
        }
        $output = $stdout.GetAwaiter().GetResult()
        $errors = $stderr.GetAwaiter().GetResult()
        Add-Content -LiteralPath $log -Encoding utf8 -Value "$output`n$errors`nexit=$($process.ExitCode)"
        if ($process.ExitCode -ne 0) { throw "运行失败 $Name，退出码 $($process.ExitCode)，见 $log" }
        $output
    } finally {
        $process.Dispose()
    }
}

. (Join-Path $PSScriptRoot 'toolchain.ps1')
$cdgkCl = (Get-Command cl.exe -CommandType Application).Source
$cdgkDumpbin = (Get-Command dumpbin.exe -CommandType Application).Source
Invoke-BridgeProgram $env:RUSTC @('-vV') $cdgkOut 'rustc' 10
Invoke-BridgeProgram $Cargo @('-Vv') $cdgkOut 'cargo' 10
$cdgkExpected = @(
    'cosmos_v1_cancel_open', 'cosmos_v1_cancel_request', 'cosmos_v1_cancel_close', 'cosmos_v1_set_cancel',
    'cosmos_v1_walk_info', 'cosmos_v1_walk_edges', 'cosmos_v1_component_info', 'cosmos_v1_component_members',
    'cosmos_v1_grid_points_at', 'cosmos_v1_distance_between', 'cosmos_v1_offset_radius',
    'cosmos_v1_offset_distance', 'cosmos_v1_offset_pair', 'cosmos_v1_nearest_count', 'cosmos_v1_wire_info', 'cosmos_v1_out_degree',
    'cosmos_v1_distance_ordinary', 'cosmos_v1_ordinary_pair',
    'cosmos_v1_network', 'cosmos_v1_face', 'cosmos_v1_polygonize', 'cosmos_v1_merge_faces', 'cosmos_v1_split',
    'cosmos_v1_part_count', 'cosmos_v1_part_info', 'cosmos_v1_part', 'cosmos_v1_network_info',
    'cosmos_v1_network_rows', 'cosmos_v1_wire_subinterval',
    'cosmos_v1_disk_union', 'cosmos_v1_disk_contacts', 'cosmos_v1_compare_round', 'cosmos_v1_round_clearances',
    'cosmos_v1_contact_info', 'cosmos_v1_contact_rows',
    'cosmos_v1_delaunay', 'cosmos_v1_constrained_delaunay', 'cosmos_v1_mesh_info', 'cosmos_v1_mesh_rows',
    'cosmos_v1_minkowski', 'cosmos_v1_convex_offset', 'cosmos_v1_convex_inset',
    'cosmos_v1_intersection_dimension', 'cosmos_v1_boundary', 'cosmos_v1_locate', 'cosmos_v1_locate_batch',
    'cosmos_v1_locate_contours', 'cosmos_v1_contour_relation', 'cosmos_v1_nearest', 'cosmos_v1_nearest_row',
    'cosmos_v1_nearest_point', 'cosmos_v1_nearest_arc', 'cosmos_v1_boolean_many', 'cosmos_v1_region_chain',
    'cosmos_v1_transform', 'cosmos_v1_project', 'cosmos_v1_projection_info', 'cosmos_v1_projection_interval',
    'cosmos_v1_measure', 'cosmos_v1_measure_words',
    'cosmos_v1_rational_calc',
    'cosmos_v1_from_curves',
    'cosmos_v1_shape', 'cosmos_v1_exact_point', 'cosmos_v1_exact_edge', 'cosmos_v1_scalar_info',
    'cosmos_v1_scalar_words', 'cosmos_v1_distance_pair', 'cosmos_v1_distance_node',
    'cosmos_v1_intersection_all', 'cosmos_v1_inset_all', 'cosmos_v1_take_parts', 'cosmos_v1_distance_at',
    'cosmos_v1_grid_info', 'cosmos_v1_grid_rows', 'cosmos_v1_display_edges', 'cosmos_v1_display_pair',
    'cosmos_v1_as_region', 'cosmos_v1_buffer', 'cosmos_v1_buffer_diameter', 'cosmos_v1_fill',
    'cosmos_v1_inset', 'cosmos_v1_offset', 'cosmos_v1_point', 'cosmos_v1_point_set',
    'cosmos_v1_point_set64', 'cosmos_v1_points', 'cosmos_v1_wire',
    'cosmos_v1_close', 'cosmos_v1_compare_distance', 'cosmos_v1_difference', 'cosmos_v1_distance',
    'cosmos_v1_export_grid', 'cosmos_v1_grid_edges', 'cosmos_v1_grid_points', 'cosmos_v1_grid_size',
    'cosmos_v1_intersection', 'cosmos_v1_open', 'cosmos_v1_rectangle', 'cosmos_v1_region',
    'cosmos_v1_region_exact', 'cosmos_v1_release', 'cosmos_v1_union', 'cosmos_v1_version',
    'cosmos_v1_wire_exact', 'cosmos_v1_xor'
) | Sort-Object

$cdgkFlavors = if ($Configuration -eq 'Both') { @('debug', 'release') } else { @($Configuration.ToLowerInvariant()) }
foreach ($flavor in $cdgkFlavors) {
    $working = Join-Path $cdgkOut "cosmos/$flavor"
    New-Item -ItemType Directory -Force -Path $working | Out-Null
    $arguments = @('build', '--offline', '--locked', '-p', 'cosmos-ffi', '--target',
        'x86_64-pc-windows-msvc', '--manifest-path', (Join-Path $cdgkRoot 'Cargo.toml'))
    if ($flavor -eq 'release') { $arguments += '--release' }
    Invoke-BridgeProgram $Cargo $arguments $working 'build' 420
    $testArguments = @($arguments)
    $testArguments[0] = 'test'
    $testArguments += @('--lib', 'context::tests::material_')
    $report = Invoke-BridgeProgram $Cargo $testArguments $working 'material-budget' 90
    if (($report -join "`n") -notmatch '(?m)^test result: ok\. 3 passed; 0 failed;') {
        throw "材料与线网资源回归须命中三项，见 $working/material-budget.log"
    }

    foreach ($test in @('complete_polygon_budget_is_checked_before_invalid_ring',
        'cancellation_binding_and_publication_keep_peak_and_failure_order')) {
        $testArguments[-1] = $test
        $report = Invoke-BridgeProgram $Cargo $testArguments $working $test 90
        if (($report -join "`n") -notmatch '(?m)^test result: ok\. 1 passed; 0 failed;') {
            throw "定点回归须命中一项，见 $working/$test.log"
        }
    }

    $dimensionArguments = @($arguments)
    $dimensionArguments[0] = 'test'
    $dimensionArguments[[array]::IndexOf($dimensionArguments, '-p') + 1] = 'cosmos-region-boundary-checker'
    $dimensionArguments += @('--lib', 'region_boolean::dimension::tests::singleton_disk_dimension_')
    $report = Invoke-BridgeProgram $Cargo $dimensionArguments $working 'dimension-cancel-budget' 240
    if (($report -join "`n") -notmatch '(?m)^test result: ok\. 2 passed; 0 failed;') {
        throw "圆盘路径及通用后备的状态计量须命中两项，见 $working/dimension-cancel-budget.log"
    }

    $artifacts = Join-Path $env:CARGO_TARGET_DIR "x86_64-pc-windows-msvc/$flavor"
    $include = Join-Path $cdgkRoot 'include/cosmos'
    $headers = (Get-ChildItem -LiteralPath $include -Filter 'cosmos*.h' -File).FullName
    Copy-Item -LiteralPath ($headers + @((Join-Path $cdgkRoot 'crates/cosmos-ffi/README.md'),
        (Join-Path $artifacts 'cosmos.dll'),(Join-Path $artifacts 'cosmos.dll.lib'))) -Destination $working -Force

    $exportOutput = Invoke-BridgeProgram $cdgkDumpbin @('/NOLOGO', '/EXPORTS', 'cosmos.dll') $working 'exports' 30
    $actual = [regex]::Matches($exportOutput, '(?m)^[ \t]+\d+[ \t]+[0-9A-F]+[ \t]+[0-9A-F]+[ \t]+(\S+)') |
        ForEach-Object { $_.Groups[1].Value } | Sort-Object
    if (($actual -join "`n") -cne ($cdgkExpected -join "`n")) { throw "DLL 导出不符，见 $working/exports.log" }

    $source = Join-Path $PSScriptRoot 'smoke.c'
    Invoke-BridgeProgram $cdgkCl @('/nologo', '/std:c11', '/utf-8', '/W4', '/WX', '/I.', '/Fe:smoke.exe',
        $source, 'cosmos.dll.lib') $working 'compile-c11' 60
    Invoke-BridgeProgram (Join-Path $working 'smoke.exe') @() $working 'smoke' 60

    $source = Join-Path $PSScriptRoot 'exact.c'
    Invoke-BridgeProgram $cdgkCl @('/nologo', '/std:c11', '/utf-8', '/W4', '/WX', '/I.', '/Fe:exact.exe',
        $source, 'cosmos.dll.lib') $working 'compile-exact-c11' 60
    Invoke-BridgeProgram (Join-Path $working 'exact.exe') @() $working 'exact' 60

    $source = Join-Path $PSScriptRoot 'material.c'
    Invoke-BridgeProgram $cdgkCl @('/nologo', '/std:c11', '/utf-8', '/W4', '/WX', '/I.', '/Fe:material.exe',
        $source, 'cosmos.dll.lib') $working 'compile-material-c11' 60
    Invoke-BridgeProgram (Join-Path $working 'material.exe') @() $working 'material' 60

    $source = Join-Path $PSScriptRoot 'views.c'
    Invoke-BridgeProgram $cdgkCl @('/nologo', '/std:c11', '/utf-8', '/W4', '/WX', '/I.', '/Fe:views.exe',
        $source, 'cosmos.dll.lib') $working 'compile-views-c11' 60
    Invoke-BridgeProgram (Join-Path $working 'views.exe') @() $working 'views' 60

    $source = Join-Path $PSScriptRoot 'rational.c'
    Invoke-BridgeProgram $cdgkCl @('/nologo', '/std:c11', '/utf-8', '/W4', '/WX', '/I.', '/Fe:rational.exe',
        $source, 'cosmos.dll.lib') $working 'compile-rational-c11' 60
    Invoke-BridgeProgram (Join-Path $working 'rational.exe') @() $working 'rational' 60

    foreach ($case in @('query', 'region-ops', 'advanced', 'finish')) {
        $source = Join-Path $PSScriptRoot "$case.c"
        Invoke-BridgeProgram $cdgkCl @('/nologo', '/std:c11', '/utf-8', '/W4', '/WX', '/I.',
            "/Fe:$case.exe", $source, 'cosmos.dll.lib') $working "compile-$case-c11" 60
        Invoke-BridgeProgram (Join-Path $working "$case.exe") @() $working $case 60
    }
}
