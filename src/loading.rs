use crate::GameState;
use bevy::{
    asset::AssetEventSystems,
    log::tracing::{instrument, *},
    prelude::*,
};
use bevy_asset_loader::prelude::*;
use bevy_common_assets::csv::{CsvAssetPlugin, LoadedCsv};
use bevy_kira_audio::AudioSource;

pub struct LoadingPlugin;

// todo: https://github.com/NiklasEi/bevy_common_assets/blob/main/examples/csv.rs

/// This plugin loads all assets using [`AssetLoader`] from a third party bevy plugin
/// Alternatively you can write the logic to load assets yourself
/// If interested, take a look at <https://bevy-cheatbook.github.io/features/assets.html>
impl Plugin for LoadingPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(CsvAssetPlugin::<WordWithStatistics>::new(&[".csv"]));

        app.add_loading_state(
            LoadingState::new(GameState::Loading)
                .continue_to_state(GameState::Menu)
                .load_collection::<Words>(), // .load_collection::<AudioAssets>()
        );
        // app.init_asset::<WordWithStatistics>();
        app.add_systems(Last, listen_to_csv_asset_messages.after(AssetEventSystems));
        // app.add_systems(Startup, load_words);
    }
}

#[derive(Resource)]
pub struct WordsHandle(Handle<LoadedCsv<WordWithStatistics>>);

fn load_words(mut cmds: Commands, asset_server: Res<AssetServer>) {
    let handle = asset_server.load::<LoadedCsv<WordWithStatistics>>("word-freq-top5000.csv");
    cmds.insert_resource(WordsHandle(handle));
}
fn listen_to_csv_asset_messages(
    mut messages: MessageReader<AssetEvent<LoadedCsv<WordWithStatistics>>>,
) {
    for msg in messages.read() {
        info!("csv message: {msg:?}");
    }
}

// the following asset collections will be loaded during the State `GameState::Loading`
// when done loading, they will be inserted as resources (see <https://github.com/NiklasEi/bevy_asset_loader>)

#[derive(AssetCollection, Resource)]
pub struct AudioAssets {
    #[asset(path = "audio/flying.ogg")]
    pub flying: Handle<AudioSource>,
}

#[derive(AssetCollection, Resource)]
pub struct TextureAssets {
    #[asset(path = "textures/bevy.png")]
    pub bevy: Handle<Image>,
    #[asset(path = "textures/github.png")]
    pub github: Handle<Image>,
}

#[derive(AssetCollection, Resource, Debug)]
pub struct Words {
    #[asset(path = "word-freq-top5000.csv")]
    pub words: Handle<LoadedCsv<WordWithStatistics>>,
}

#[derive(serde::Deserialize, Asset, TypePath, Debug)]
pub struct WordWithStatistics {
    rank: String,
    word: String,
    part_of_speech: String,
    frequency: String,
    dispersion: String,
}

#[derive(Asset, TypePath, Debug)]
pub struct Word(String);

#[cfg(test)]
mod test {
    use std::time::Duration;

    use crate::loading::WordWithStatistics;
    use bevy::{
        app::ScheduleRunnerPlugin,
        asset::{AssetEventSystems, io::embedded::GetAssetServer},
        log::LogPlugin,
        prelude::*,
        time::{TimePlugin, common_conditions::once_after_delay},
    };
    use bevy_common_assets::csv::{CsvAssetPlugin, LoadedCsv};

    // side quest: figure out how `AssetServer::wait_for_asset` could be used
    #[test]
    fn test_load_words() {
        let mut app = bevy::app::App::default();

        let asset_plugin = AssetPlugin::default();

        app.add_plugins((
            ScheduleRunnerPlugin::default(),
            asset_plugin,
            LogPlugin::default(),
            TaskPoolPlugin::default(),
            TimePlugin,
        ));

        app.add_plugins(CsvAssetPlugin::<WordWithStatistics>::new(&[".csv"]));

        #[derive(Resource)]
        struct WordsHandle(Handle<LoadedCsv<WordWithStatistics>>);

        fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
            let handle =
                asset_server.load::<LoadedCsv<WordWithStatistics>>("word-freq-top5000.csv");
            commands.insert_resource(WordsHandle(handle));
        }

        fn listen(mut asset_messages: MessageReader<AssetEvent<LoadedCsv<WordWithStatistics>>>) {
            for msg in asset_messages.read() {
                info!("csv asset msg: {msg:?}");
            }
        }

        fn print_csv(assets: Res<Assets<LoadedCsv<WordWithStatistics>>>, time: Res<Time>) {
            for (id, asset) in assets.iter() {
                let csv = &asset.rows;
                // info!("{id:?}: {csv:?}");
                info!(
                    "loaded {} csv rows with asset id {id}\nin {:?}",
                    csv.len(),
                    time.elapsed()
                )
            }
        }

        fn shutdown(mut commands: Commands) {
            commands.write_message(AppExit::Success);
        }

        app.add_systems(Startup, setup);
        app.add_systems(Last, listen.after(AssetEventSystems));
        app.add_systems(
            Update,
            print_csv.run_if(resource_changed::<Assets<LoadedCsv<WordWithStatistics>>>), // runs twice for some reason
        );
        app.add_systems(
            Update,
            shutdown.run_if(once_after_delay(Duration::from_secs_f32(2.0))),
        );
        app.run();
    }

    #[derive(serde::Deserialize, Asset, TypePath, Debug)]
    struct PocValue {
        a: u32,
        b: u32,
    }

    #[test]
    #[ignore]
    fn test_asset_poc() {
        let mut app = bevy::app::App::default();

        let asset_plugin = AssetPlugin::default();
        app.add_plugins((
            ScheduleRunnerPlugin::default(),
            asset_plugin,
            LogPlugin::default(),
            TaskPoolPlugin::default(),
            CsvAssetPlugin::<PocValue>::new(&[".csv"]),
        ));

        let handle = app
            .get_asset_server()
            .load::<LoadedCsv<PocValue>>("test.csv");

        info!("handle: {handle:?}");

        fn print_poc(assets: Res<Assets<LoadedCsv<PocValue>>>) {
            info!(
                "last changed: {:?}\nadded: {:?}",
                assets.last_changed(),
                assets.added()
            );
            for (id, asset) in assets.iter() {
                let csv = &asset.rows;
                info!("{id:?}: {csv:?}");
            }
        }

        app.add_systems(
            Update,
            print_poc.run_if(
                resource_changed::<Assets<LoadedCsv<PocValue>>>
                    .and_then(not(resource_added::<Assets<LoadedCsv<PocValue>>>)),
            ),
        );

        app.run();
    }
}
