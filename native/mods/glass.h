#pragma once
// The taskbar's glass: its background and its top line, and Task View.
void GlassOnTaskbarFrame(void* frame);  // on the taskbar's own thread
void GlassStart();
void GlassSettingsChanged();
void GlassStop();
