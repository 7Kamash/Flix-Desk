const fs=require('fs');const p=process.argv[2];let s=fs.readFileSync(p,'utf8').replace(/\r\n/g,'\n');
function rep(a,b){const n=s.split(a).length-1;if(n!==1)throw new Error(n+' matches: '+a);s=s.replace(a,()=>b)}
rep('#include <windhawk_utils.h>\n','#include <windhawk_utils.h>\n#include "glass.h"\n');
rep(`    int ret = TaskbarFrame_MeasureOverride_Original(pThis, size, resultSize);

    g_pendingMeasureOverride = false;
`,`    int ret = TaskbarFrame_MeasureOverride_Original(pThis, size, resultSize);

    GlassOnTaskbarFrame(pThis);  // Flix Desk

    g_pendingMeasureOverride = false;
`);
rep(`    LoadSettings();

    if (!HookTaskbarDllSymbols()) {`,`    LoadSettings();
    GlassStart();  // Flix Desk

    if (!HookTaskbarDllSymbols()) {`);
rep(`    g_unloading = true;

    ApplySettings(`,`    g_unloading = true;

    GlassStop();  // Flix Desk

    ApplySettings(`);
rep(`    LoadSettings();

    ApplySettings(g_settings.taskbarHeight);
}`,`    // Flix Desk: a new color alone doesn't resize the taskbar.
    auto old = g_settings;
    LoadSettings();
    if (memcmp(&old, &g_settings, sizeof(old)) != 0) {
        ApplySettings(g_settings.taskbarHeight);
    }
    GlassSettingsChanged();
}`);
fs.writeFileSync(p,s);
