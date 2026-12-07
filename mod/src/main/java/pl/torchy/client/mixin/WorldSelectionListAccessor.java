package pl.torchy.client.mixin;

import java.util.List;
import net.minecraft.client.gui.screens.worldselection.WorldSelectionList;
import net.minecraft.world.level.storage.LevelSummary;
import org.jspecify.annotations.Nullable;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.gen.Accessor;
import org.spongepowered.asm.mixin.gen.Invoker;

/** Lets the Torchy worlds screen use the vanilla world list without drawing it. */
@Mixin(WorldSelectionList.class)
public interface WorldSelectionListAccessor {
	@Invoker("pollLevelsIgnoreErrors")
	@Nullable List<LevelSummary> torchy$poll();

	@Invoker("handleNewLevels")
	void torchy$handle(@Nullable List<LevelSummary> levels);

	@Accessor("currentlyDisplayedLevels")
	@Nullable List<LevelSummary> torchy$current();
}
