package pl.torchy.client.hud;

import pl.torchy.client.config.ModuleState;

/** Hides falling rain and snow on your screen (the weather itself does not change). */
public final class ClearWeatherModule extends Module {
	public ClearWeatherModule() {
		super("clearweather", "Czysta pogoda", "Bez deszczu i śniegu", "Nie rysuje spadającego deszczu, śniegu ani kropel na ziemi i wycisza deszcz. Pogoda w świecie się nie zmienia, inni gracze widzą ją normalnie.", Category.OTHER, null);
	}

	@Override
	protected ModuleState defaults() {
		return new ModuleState(false, 0, 0, 0);
	}

	@Override
	public String sliderLabel() {
		return null;
	}

	@Override
	public String sliderValue() {
		return "";
	}
}
