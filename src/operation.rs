use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::model::OperationError;

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Empty {}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "operation", content = "args")]
pub enum Operation {
    #[serde(rename = "ping")]
    Ping(Empty),
    #[serde(rename = "context")]
    Context(Empty),
    #[serde(rename = "hostProbe", alias = "host_probe")]
    HostProbe(HostProbeArgs),
    #[serde(rename = "song", alias = "session_get")]
    Song(Empty),
    #[serde(rename = "tracks", alias = "tracks_list")]
    Tracks(TrackQuery),
    #[serde(rename = "trackEventInput", alias = "track_event_input_get")]
    TrackEventInput(TrackEventInput),
    #[serde(rename = "trackFormats", alias = "track_formats")]
    TrackFormats(Empty),
    #[serde(rename = "channels", alias = "channels_list")]
    Channels(ChannelList),
    #[serde(rename = "panner", alias = "panner_get")]
    Panner(PannerQuery),
    #[serde(rename = "setPanner", alias = "panner_set")]
    SetPanner(PannerSet),
    #[serde(rename = "splitters", alias = "splitters_list")]
    Splitters(SplittersQuery),
    #[serde(rename = "setSplitter", alias = "splitter_set")]
    SetSplitter(SplitterSet),
    #[serde(rename = "meters")]
    Meters(Empty),
    #[serde(rename = "notes")]
    Notes(NotesQuery),
    #[serde(rename = "plugins", alias = "plugins_list")]
    Plugins(PluginQuery),
    #[serde(rename = "pluginCatalog", alias = "plugin_catalog")]
    PluginCatalog(PluginCatalogQuery),
    #[serde(rename = "inserts")]
    Inserts(ChannelQuery),
    #[serde(rename = "sends")]
    Sends(ChannelQuery),
    #[serde(
        rename = "scopeSidechainAssignmentGet",
        alias = "scope_sidechain_assignment_get"
    )]
    ScopeSidechainAssignmentGet(ScopeSidechainAssignmentGet),
    #[serde(rename = "scopeHeldCaptureGet", alias = "scope_held_capture_get")]
    ScopeHeldCaptureGet(ScopeHeldCaptureGet),
    #[serde(
        rename = "scopeSidechainAssignmentRemove",
        alias = "scope_sidechain_assignment_remove"
    )]
    ScopeSidechainAssignmentRemove(ScopeSidechainAssignmentRemove),
    #[serde(
        rename = "scopeSidechainAssignmentCreate",
        alias = "scope_sidechain_assignment_create"
    )]
    ScopeSidechainAssignmentCreate(ScopeSidechainAssignmentGet),
    #[serde(rename = "setSend", alias = "send_set")]
    SetSend(SendSet),
    #[serde(rename = "setInsertBypass", alias = "plugin_bypass")]
    SetInsertBypass(InsertBypass),
    #[serde(rename = "setAutomation", alias = "automation_mode_set")]
    SetAutomation(AutomationSet),
    #[serde(rename = "metronome")]
    Metronome(Metronome),
    #[serde(rename = "takes")]
    Takes(Takes),
    #[serde(rename = "trackState")]
    TrackState(TrackState),
    #[serde(rename = "editEvents", alias = "events_edit")]
    EditEvents(EditEvents),
    #[serde(rename = "pluginParams", alias = "plugin_parameters")]
    PluginParams(PluginParams),
    #[serde(
        rename = "pluginMultiChildParameters",
        alias = "plugin_multi_child_parameters"
    )]
    PluginMultiChildParameters(PluginMultiChildParameters),
    #[serde(
        rename = "pluginMultiChildFilterEnvSet",
        alias = "plugin_multi_child_filter_env_set"
    )]
    PluginMultiChildFilterEnvSet(PluginMultiChildFilterEnvSet),
    #[serde(rename = "pluginMultiAddMaiTai", alias = "plugin_multi_add_mai_tai")]
    PluginMultiAddMaiTai(PluginMultiAddMaiTai),
    #[serde(rename = "externalPortMenu", alias = "external_port_menu")]
    ExternalPortMenu(ExternalPortMenu),
    #[serde(rename = "externalStereoSendSet", alias = "external_stereo_send_set")]
    ExternalStereoSendSet(ExternalStereoSendSet),
    #[serde(rename = "pluginChoices", alias = "plugin_parameter_choices")]
    PluginChoices(PluginChoices),
    #[serde(rename = "pluginParameterDetails", alias = "plugin_parameter_details")]
    PluginParameterDetails(PluginParameterDetails),
    #[serde(rename = "pluginParameterFormat", alias = "plugin_parameter_format")]
    PluginParameterFormat(PluginParameterFormat),
    #[serde(rename = "pluginParameterDigest", alias = "plugin_parameter_digest")]
    PluginParameterDigest(PluginParameterDigest),
    #[serde(rename = "pluginModels", alias = "plugin_models")]
    PluginModels(PluginModels),
    #[serde(rename = "pluginInspect", alias = "plugin_inspect")]
    PluginInspect(PluginParams),
    #[serde(rename = "impactOutputSet", alias = "impact_output_set")]
    ImpactOutputSet(ImpactOutputSet),
    #[serde(rename = "pedalboardSlotSwap", alias = "pedalboard_slot_swap")]
    PedalboardSlotSwap(PedalboardSlotSwap),
    #[serde(rename = "pluginEditorOpen", alias = "plugin_editor_open")]
    PluginEditorOpen(PluginEditor),
    #[serde(rename = "pluginState", alias = "plugin_state")]
    PluginState(PluginState),
    #[serde(rename = "insertChainState", alias = "insert_chain_state")]
    InsertChainState(InsertChainState),
    #[serde(rename = "insertSlotMove", alias = "insert_slot_move")]
    InsertSlotMove(InsertSlotMove),
    #[serde(rename = "insertSlotRemove", alias = "insert_slot_remove")]
    InsertSlotRemove(InsertSlotRemove),
    #[serde(rename = "insertSplitterRemove", alias = "insert_splitter_remove")]
    InsertSplitterRemove(InsertSplitterRemove),
    #[serde(
        rename = "insertSplitterRemoveEmptyNested",
        alias = "insert_splitter_remove_empty_nested"
    )]
    InsertSplitterRemoveEmptyNested(InsertSplitterRemoveEmptyNested),
    #[serde(
        rename = "insertSplitterRemoveOneLaneNested",
        alias = "insert_splitter_remove_one_lane_nested"
    )]
    InsertSplitterRemoveOneLaneNested(InsertSplitterRemoveOneLaneNested),
    #[serde(rename = "insertSplitterAdd", alias = "insert_splitter_add")]
    InsertSplitterAdd(InsertSplitterAdd),
    #[serde(rename = "pluginPresets", alias = "plugin_presets")]
    PluginPresets(PluginPresets),
    #[serde(rename = "fabfilterPresetApply", alias = "fabfilter_preset_apply")]
    FabfilterPresetApply(crate::fabfilter::PresetApply),
    #[serde(rename = "serum2PresetApply", alias = "serum2_preset_apply")]
    Serum2PresetApply(crate::serum::PresetApply),
    #[serde(rename = "serum2EventInputSet", alias = "serum2_event_input_set")]
    Serum2EventInputSet(crate::serum::EventInputSet),
    #[serde(rename = "pluginAction", alias = "plugin_action")]
    PluginAction(PluginAction),
    #[serde(rename = "editChorderAutofill", alias = "chorder_autofill_set")]
    EditChorderAutofill(ChorderAutofillSet),
    #[serde(rename = "chorderLearningGet", alias = "chorder_learning_get")]
    ChorderLearningGet(ChorderLearningGet),
    #[serde(rename = "chorderChordsGet", alias = "chorder_chords_get")]
    ChorderChordsGet(ChorderChordsGet),
    #[serde(rename = "chorderAudition", alias = "chorder_audition")]
    ChorderAudition(ChorderAudition),
    #[serde(rename = "chorderLearningSet", alias = "chorder_learning_set")]
    ChorderLearningSet(ChorderLearningSet),
    #[serde(rename = "setPluginParam", alias = "plugin_parameter_set")]
    SetPluginParam(PluginSet),
    #[serde(rename = "setChannel", alias = "channel_set")]
    SetChannel(ChannelSet),
    #[serde(rename = "setChannelLabel")]
    SetChannelLabel(ChannelLabel),
    #[serde(rename = "setChannelColor")]
    SetChannelColor(ChannelColor),
    #[serde(rename = "setTransport", alias = "transport_set")]
    SetTransport(TransportSet),
    #[serde(rename = "transport")]
    Transport(TransportAction),
    #[serde(rename = "setLoop", alias = "loop_set")]
    SetLoop(LoopSet),
    #[serde(rename = "addTrack")]
    AddTrack(AddTrack),
    #[serde(rename = "selectTrack")]
    SelectTrack(SelectTrack),
    #[serde(rename = "listCommands", alias = "commands_search")]
    ListCommands(CommandQuery),
    #[serde(rename = "command", alias = "command_run")]
    Command(Command),
    #[serde(rename = "trackTask", alias = "track_task")]
    TrackTask(TrackTask),
    #[serde(rename = "editNotes", alias = "notes_edit")]
    EditNotes(EditNotes),
    #[serde(rename = "midiProgramPartAdd", alias = "midi_program_part_add")]
    MidiProgramPartAdd(MidiProgramPartAdd),
    #[serde(rename = "markers")]
    Markers(Empty),
    #[serde(rename = "addMarker")]
    AddMarker(AddMarker),
    #[serde(rename = "deleteMarker")]
    DeleteMarker(DeleteMarker),
    #[serde(rename = "selectEvents")]
    SelectEvents(SelectEvents),
    #[serde(rename = "save")]
    Save(Save),
    #[serde(rename = "undo")]
    Undo(Steps),
    #[serde(rename = "redo")]
    Redo(Steps),
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChannelList {
    /// Include the mixer strip's signed 32-bit ARGB value when the surface reports it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include_color: Option<bool>,
    /// Include each identifiable audio channel's selection in the mixer console.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include_selection: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TrackQuery {
    pub name: Option<String>,
    pub events: Option<bool>,
    pub max_events: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TrackEventInput {
    #[schemars(length(min = 1, max = 256))]
    pub track: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HostProbeArgs {
    pub channel: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NotesQuery {
    pub track: String,
    pub max_notes: Option<u32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PluginQuery {
    pub kind: Option<PluginKind>,
    pub filter: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PluginKind {
    Effect,
    Instrument,
    NoteEffect,
    MixFx,
    Panner,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PluginCatalogQuery {
    pub category: PluginCategory,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub enum PluginCategory {
    AudioEffect,
    AudioSynth,
    MusicEffect,
    AudioPanner,
    #[serde(alias = "MixEffect")]
    AudioMixEffect,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChannelQuery {
    pub channel: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PannerQuery {
    pub channel: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PannerSet {
    pub channel: String,
    pub param: PannerField,
    pub value: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum PannerField {
    StereoMode,
    PanX1,
    PanX2,
    PanWidth,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScopeSidechainAssignmentGet {
    pub source_channel: String,
    pub scope_channel: String,
    pub expected_instance: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScopeHeldCaptureGet {
    pub scope_channel: String,
    pub expected_instance: String,
    pub page: Option<ScopeCapturePage>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScopeCapturePage {
    #[schemars(range(max = 79999))]
    pub offset: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_capture_sha256: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScopeSidechainAssignmentRemove {
    pub source_channel: String,
    pub scope_channel: String,
    pub expected_instance: String,
    pub expected_send: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SplittersQuery {
    pub channel: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SplitterSet {
    pub channel: String,
    pub node: String,
    pub label: String,
    pub param: SplitterParam,
    pub value: f64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
pub enum SplitterParam {
    #[serde(rename = "numOutputs")]
    NumOutputs,
    #[serde(rename = "splitMode")]
    SplitMode,
    #[serde(rename = "gain[1]")]
    Gain1,
    #[serde(rename = "gain[2]")]
    Gain2,
    #[serde(rename = "gain[3]")]
    Gain3,
    #[serde(rename = "gain[4]")]
    Gain4,
    #[serde(rename = "gain[5]")]
    Gain5,
    #[serde(rename = "mute[1]")]
    Mute1,
    #[serde(rename = "mute[2]")]
    Mute2,
    #[serde(rename = "mute[3]")]
    Mute3,
    #[serde(rename = "mute[4]")]
    Mute4,
    #[serde(rename = "mute[5]")]
    Mute5,
    #[serde(rename = "splitFreq[1]")]
    SplitFreq1,
    #[serde(rename = "splitFreq[2]")]
    SplitFreq2,
    #[serde(rename = "splitFreq[3]")]
    SplitFreq3,
    #[serde(rename = "splitFreq[4]")]
    SplitFreq4,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SendSet {
    pub channel: String,
    pub index: u32,
    pub level: Option<f64>,
    pub muted: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct InsertBypass {
    pub channel: String,
    pub slot: InsertSlot,
    pub plugin: Option<String>,
    pub bypassed: bool,
    pub expected_instance: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum InsertSlot {
    Index(u32),
    All(AllSlots),
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum AllSlots {
    All,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AutomationSet {
    pub channel: String,
    pub mode: AutomationMode,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum AutomationMode {
    Off,
    Read,
    Touch,
    Latch,
    Write,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Metronome {
    pub click: Option<bool>,
    pub precount: Option<bool>,
    pub preroll: Option<bool>,
    pub precount_bars: Option<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Takes {
    pub track: String,
    pub action: TakeAction,
    pub take: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum TakeAction {
    List,
    Next,
    Previous,
    Unpack,
    Goto,
    Add,
    Duplicate,
    Retrospective,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TrackState {
    pub track: String,
    pub action: TrackAction,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum TrackAction {
    Hide,
    Duplicate,
    ShowAll,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EditEvents {
    pub track: String,
    pub action: EventAction,
    pub at: Option<TimePoint>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum EventAction {
    Mute,
    Unmute,
    Quantize,
    TransposeUp,
    TransposeDown,
    Split,
    TrimStart,
    TrimEnd,
    Merge,
    Delete,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PluginParams {
    pub channel: Option<String>,
    pub slot: Option<u32>,
    pub kind: Option<PluginKind>,
    pub track: Option<String>,
    pub plugin: Option<String>,
    #[serde(default)]
    pub names: Vec<String>,
    /// Native enumeration offset when names is empty.
    pub offset: Option<u32>,
    /// Native enumeration page size, from 1 to 128 (default 64).
    pub limit: Option<u32>,
    pub source: Option<ParameterSource>,
    /// Bind subsequent pages to the native instance returned by the first page.
    pub expected_instance: Option<String>,
    pub include_nodes: Option<bool>,
    pub node_scope: Option<NodeScope>,
    /// Add sequential Music fixture observations around the native inspection.
    #[serde(
        default,
        deserialize_with = "context_option",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "bool")]
    pub include_context: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PluginMultiChildParameters {
    #[schemars(length(min = 1, max = 512))]
    pub track: String,
    #[schemars(length(equal = 36))]
    pub expected_instance: String,
    pub child_slot: MultiChildSlot,
    #[schemars(length(equal = 36))]
    pub expected_child_slot: String,
    #[schemars(length(equal = 36))]
    pub expected_child_instance: String,
    #[schemars(range(min = 0, max = 1_000_000))]
    pub offset: Option<u32>,
    #[schemars(range(min = 1, max = 128))]
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PluginMultiChildFilterEnvSet {
    #[schemars(length(min = 1, max = 512))]
    pub track: String,
    #[schemars(length(equal = 36))]
    pub expected_instance: String,
    pub child_slot: MultiChildSlot,
    #[schemars(length(equal = 36))]
    pub expected_child_slot: String,
    #[schemars(length(equal = 36))]
    pub expected_child_instance: String,
    #[schemars(regex(pattern = "^[0-9a-fA-F]{16}$"))]
    pub expected_float_bits: String,
    #[schemars(regex(pattern = "^[0-9a-fA-F]{16}$"))]
    pub float_bits: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PluginMultiAddMaiTai {
    #[schemars(length(min = 1, max = 512))]
    pub track: String,
    #[schemars(length(equal = 36))]
    pub expected_instance: String,
    #[schemars(length(equal = 36))]
    pub expected_folder: String,
    #[schemars(length(equal = 36))]
    pub expected_graph: String,
    #[schemars(length(equal = 36))]
    pub expected_child_slot: String,
    #[schemars(length(equal = 36))]
    pub expected_child_instance: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
pub enum MultiChildSlot {
    Inst01,
    Inst02,
}

fn context_option<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<bool>, D::Error> {
    bool::deserialize(deserializer).map(Some)
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum NodeScope {
    Target,
    Graph,
    PluginController,
    CvPorts,
    CvPortParameters,
    CvPresetTarget,
    ImpactOutputs,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ParameterSource {
    Auto,
    Dsp,
    Controller,
    LevelMeter,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PluginChoices {
    pub channel: Option<String>,
    pub slot: Option<u32>,
    pub kind: Option<PluginKind>,
    pub track: Option<String>,
    pub plugin: Option<String>,
    pub param: String,
    pub offset: Option<u32>,
    pub limit: Option<u32>,
    pub source: Option<ParameterSource>,
    pub expected_instance: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PluginParameterDetails {
    pub channel: Option<String>,
    pub slot: Option<u32>,
    pub kind: Option<PluginKind>,
    pub track: Option<String>,
    pub plugin: String,
    pub param: String,
    pub source: ParameterSource,
    pub expected_instance: String,
    pub include_owner: Option<bool>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub compare_gui: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChorderAutofillSet {
    pub track: String,
    pub slot: u32,
    pub enabled: bool,
    pub expected_instance: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChorderLearningGet {
    #[schemars(length(min = 1, max = 256))]
    pub track: String,
    #[schemars(range(min = 0, max = 15))]
    pub slot: u32,
    pub expected_instance: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExternalPortMenu {
    #[schemars(length(min = 1, max = 256))]
    pub channel: String,
    #[schemars(range(min = 0, max = 15))]
    pub slot: u32,
    pub plugin: String,
    pub expected_instance: String,
    pub port: ExternalPort,
    #[serde(default, skip_serializing_if = "is_false_provenance")]
    #[schemars(
        description = "Defaults to false. True brackets current mapped-bank target resolution around sequential fixed Stereo Send public identity reads. It proves neither atomicity nor continuous active-mixer membership; menuData typed values and selection authority remain unavailable."
    )]
    pub provenance: bool,
    #[serde(default, skip_serializing_if = "is_false_provenance")]
    #[schemars(
        description = "Defaults to false. True requires provenance=true and exact Stereo Send. It performs two fixed public category/checkOnly queries with flags exactly1, no selection or flags0 execution; callbacks may run and no global-filter or audio/persistence success is implied."
    )]
    pub include_check_only: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ExternalStereoSendDestination {
    Main,
    None,
}
impl ExternalStereoSendDestination {
    pub fn name(self) -> &'static str {
        match self {
            Self::Main => "main",
            Self::None => "none",
        }
    }
    pub fn display(self) -> (&'static str, &'static str) {
        match self {
            Self::Main => ("없음", "메인"),
            Self::None => ("메인", "없음"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExternalStereoSendSet {
    #[schemars(length(min = 1, max = 256))]
    pub channel: String,
    #[schemars(range(min = 0, max = 15))]
    pub slot: u32,
    #[schemars(length(equal = 36))]
    pub expected_instance: String,
    pub expected_current: ExternalStereoSendDestination,
    pub destination: ExternalStereoSendDestination,
}

fn is_false_provenance(value: &bool) -> bool {
    !*value
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ExternalPort {
    Send,
    Return,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChorderChordsGet {
    #[schemars(length(min = 1, max = 256))]
    pub track: String,
    #[schemars(range(min = 0, max = 15))]
    pub slot: u32,
    pub expected_instance: String,
    #[schemars(range(min = 0, max = 127))]
    pub offset: u32,
    #[schemars(range(min = 1, max = 16))]
    pub limit: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum ChorderAudition {
    Prepare {
        track: String,
        slot: u32,
        expected_instance: String,
    },
    Play {
        permit: String,
    },
    Status {
        permit: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChorderLearningSet {
    #[schemars(length(min = 1, max = 256))]
    pub track: String,
    #[schemars(range(min = 0, max = 15))]
    pub slot: u32,
    pub expected_instance: String,
    pub change: ChorderLearningChange,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ChorderLearningChange {
    LearnMode {
        enabled: bool,
    },
    InputPitch {
        #[schemars(required)]
        pitch: ChorderLearningPitch,
    },
    ChordNote {
        expected_input_pitch: ChorderMidiPitch,
        output_pitch: ChorderMidiPitch,
        enabled: bool,
    },
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
#[serde(transparent)]
pub struct ChorderMidiPitch(#[schemars(range(min = 0, max = 127))] pub u8);

impl<'de> Deserialize<'de> for ChorderMidiPitch {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match Value::deserialize(deserializer)? {
            Value::Number(number) => number
                .as_u64()
                .filter(|value| *value <= 127)
                .map(|value| Self(value as u8))
                .ok_or_else(|| serde::de::Error::custom("MIDI pitch must be an integer 0..127")),
            _ => Err(serde::de::Error::custom(
                "MIDI pitch must be an integer 0..127",
            )),
        }
    }
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
#[serde(transparent)]
pub struct ChorderLearningPitch(#[schemars(range(min = 0, max = 127))] pub Option<u8>);

impl<'de> Deserialize<'de> for ChorderLearningPitch {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match Value::deserialize(deserializer)? {
            Value::Null => Ok(Self(None)),
            Value::Number(number) => number
                .as_u64()
                .filter(|value| *value <= 127)
                .map(|value| Self(Some(value as u8)))
                .ok_or_else(|| serde::de::Error::custom("pitch must be null or an integer 0..127")),
            _ => Err(serde::de::Error::custom(
                "pitch must be null or an integer 0..127",
            )),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PluginParameterFormat {
    pub channel: Option<String>,
    pub slot: Option<u32>,
    pub kind: Option<PluginKind>,
    pub track: Option<String>,
    pub plugin: String,
    pub param: String,
    pub source: ParameterSource,
    pub expected_instance: String,
    pub values: Vec<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PluginParameterDigest {
    pub channel: Option<String>,
    pub slot: Option<u32>,
    pub kind: Option<PluginKind>,
    pub track: Option<String>,
    pub plugin: String,
    pub source: ParameterDigestSource,
    pub expected_instance: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ParameterDigestSource {
    Dsp,
    Controller,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PluginModels {
    pub channel: Option<String>,
    pub slot: Option<u32>,
    pub kind: Option<PluginKind>,
    pub track: Option<String>,
    pub plugin: String,
    pub expected_instance: String,
    pub catalog: ModelCatalog,
    #[schemars(range(min = 0, max = 4096))]
    pub offset: Option<u32>,
    #[schemars(range(min = 1, max = 32))]
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ModelCatalog {
    Categories,
    Effects,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PluginEditor {
    pub channel: Option<String>,
    pub slot: Option<u32>,
    pub kind: Option<PluginKind>,
    pub track: Option<String>,
    pub plugin: String,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PluginState {
    pub channel: Option<String>,
    pub slot: Option<u32>,
    pub kind: Option<PluginKind>,
    pub track: Option<String>,
    pub plugin: String,
    pub expected_instance: String,
    pub action: PluginStateAction,
    pub token: Option<String>,
}

impl<'de> Deserialize<'de> for PluginState {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        if value["action"] == "inspect_cv_port_structure"
            && value.as_object().is_none_or(|object| {
                object.keys().any(|key| {
                    !["kind", "track", "plugin", "expected_instance", "action"]
                        .contains(&key.as_str())
                })
            })
        {
            return Err(serde::de::Error::custom(
                "CV structure accepts only its fixed instrument target",
            ));
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Input {
            channel: Option<String>,
            slot: Option<u32>,
            kind: Option<PluginKind>,
            track: Option<String>,
            plugin: String,
            expected_instance: String,
            action: PluginStateAction,
            token: Option<String>,
        }
        let input: Input = serde_json::from_value(value).map_err(serde::de::Error::custom)?;
        Ok(Self {
            channel: input.channel,
            slot: input.slot,
            kind: input.kind,
            track: input.track,
            plugin: input.plugin,
            expected_instance: input.expected_instance,
            action: input.action,
            token: input.token,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PluginStateAction {
    InspectCvPortStructure,
    ReadRumbleState,
    ReadMustangState,
    ReadRumbleParameters,
    ReadRumbleNamedParameters,
    InspectRumbleSerialization,
    Capture,
    Restore,
    Release,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct InsertChainState {
    #[schemars(length(min = 1, max = 256))]
    pub channel: String,
    pub action: InsertChainStateAction,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include_routing: Option<bool>,
    #[serde(default, deserialize_with = "supplied_optional_string")]
    #[schemars(with = "String")]
    pub token: Option<String>,
    #[serde(default, deserialize_with = "supplied_optional_string")]
    #[schemars(with = "String")]
    pub expected_folder: Option<String>,
}

fn supplied_optional_string<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    String::deserialize(deserializer).map(Some)
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum InsertChainStateAction {
    Capture,
    Restore,
    Release,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct InsertSlotMove {
    #[schemars(length(min = 1, max = 256))]
    pub channel: String,
    pub slot: u32,
    #[schemars(length(min = 1, max = 256))]
    pub plugin: String,
    pub expected_instance: String,
    pub expected_graph: String,
    pub source_node: String,
    pub after_node: String,
    pub following_node: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = 0, max = 1))]
    pub branch: Option<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct InsertSlotRemove {
    #[schemars(length(min = 1, max = 256))]
    pub channel: String,
    pub slot: u32,
    #[schemars(length(min = 1, max = 256))]
    pub plugin: String,
    pub expected_instance: String,
    pub expected_graph: String,
    pub preceding_slot_node: String,
    pub removed_slot_node: String,
    pub following_slot_node: String,
    pub expected_removed_instance: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct InsertSplitterAdd {
    #[schemars(length(min = 1, max = 256))]
    pub channel: String,
    pub slot: u32,
    #[schemars(length(min = 1, max = 256))]
    pub plugin: String,
    pub expected_instance: String,
    pub expected_graph: String,
    pub after_node: String,
    pub following_node: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct InsertSplitterRemove {
    #[schemars(length(min = 1, max = 256))]
    pub channel: String,
    pub slot: u32,
    #[schemars(length(min = 1, max = 256))]
    pub plugin: String,
    pub expected_instance: String,
    pub expected_graph: String,
    pub splitter_node: String,
    pub merger_node: String,
    pub first_slot_node: String,
    pub second_slot_node: String,
    /// The optional second effect on the first branch, immediately before the merger.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_branch_tail_node: Option<String>,
    /// The optional second effect on the second branch, immediately before the merger.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub second_branch_tail_node: Option<String>,
    /// Ordered nodes after each branch head for a three-effect and a one-effect branch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch_continuations: Option<[Vec<String>; 2]>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct InsertSplitterRemoveEmptyNested {
    #[schemars(length(min = 1, max = 256))]
    pub channel: String,
    #[schemars(range(min = 0, max = 0))]
    pub slot: u32,
    pub plugin: String,
    pub expected_instance: String,
    pub expected_graph: String,
    pub splitter_node: String,
    pub merger_node: String,
    pub predecessor_slot_node: String,
    pub successor_merger_node: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct InsertSplitterRemoveOneLaneNested {
    #[schemars(length(min = 1, max = 256))]
    pub channel: String,
    #[schemars(range(min = 0, max = 0))]
    pub slot: u32,
    pub plugin: String,
    pub expected_instance: String,
    pub expected_graph: String,
    pub splitter_node: String,
    pub merger_node: String,
    pub predecessor_slot_node: String,
    pub successor_merger_node: String,
    pub occupied_slot_node: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PluginAction {
    pub channel: Option<String>,
    pub slot: Option<u32>,
    pub kind: Option<PluginKind>,
    pub track: Option<String>,
    pub plugin: String,
    pub expected_instance: String,
    pub action: PluginButtonAction,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "supplied_chorder_clear_guard"
    )]
    pub chorder_guard: Option<ChorderClearGuard>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChorderClearGuard {
    pub expected_input_pitch: ChorderMidiPitch,
    #[schemars(length(min = 64, max = 64), regex(pattern = "^[0-9a-f]{64}$"))]
    pub expected_model_sha256: String,
}

fn supplied_chorder_clear_guard<'de, D>(
    deserializer: D,
) -> Result<Option<ChorderClearGuard>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    ChorderClearGuard::deserialize(deserializer).map(Some)
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PedalboardSlotSwap {
    pub channel: String,
    pub slot: u32,
    pub expected_instance: String,
    #[schemars(range(min = 1, max = 8))]
    pub first_slot: u8,
    #[schemars(range(min = 1, max = 8))]
    pub second_slot: u8,
    pub expected_first_model: String,
    pub expected_second_model: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_rack_sha256: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ImpactOutputSet {
    pub track: String,
    pub expected_instance: String,
    #[schemars(range(min = 1, max = 31))]
    pub output_index: u32,
    pub output_name: String,
    pub expected_active: bool,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PluginButtonAction {
    SwapFilterFrequencies,
    ResetMeterHold,
    ResetMeterLoudness,
    ResetMinimumReduction,
    RetriggerScope,
    ClearChorderSelected,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PluginPresets {
    pub channel: Option<String>,
    pub slot: Option<u32>,
    pub kind: Option<PluginKind>,
    pub track: Option<String>,
    pub plugin: String,
    pub expected_instance: String,
    pub action: PluginPresetAction,
    pub catalog_token: Option<String>,
    pub index: Option<u32>,
    pub offset: Option<u32>,
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PluginPresetAction {
    List,
    Apply,
    Release,
    InspectCvPresetSettings,
    ApplyCvPresetSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PluginSet {
    pub channel: Option<String>,
    pub slot: Option<u32>,
    pub kind: Option<PluginKind>,
    pub track: Option<String>,
    pub plugin: String,
    pub param: String,
    pub value: Option<f64>,
    pub normalized: Option<f64>,
    pub text: Option<String>,
    pub float_bits: Option<String>,
    pub source: Option<ParameterSource>,
    pub expected_instance: Option<String>,
    /// Check the native value through a separate bound read after the write.
    pub readback: Option<bool>,
    #[serde(
        default,
        deserialize_with = "supplied_edit_lifecycle",
        skip_serializing_if = "Option::is_none"
    )]
    pub edit_lifecycle: Option<PluginEditLifecycle>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PluginEditLifecycle {
    NativeUser,
}

fn supplied_edit_lifecycle<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<PluginEditLifecycle>, D::Error> {
    PluginEditLifecycle::deserialize(deserializer).map(Some)
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChannelSet {
    pub channel: String,
    pub field: ChannelField,
    pub value: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub enum ChannelField {
    #[serde(rename = "volume")]
    Volume,
    #[serde(rename = "pan")]
    Pan,
    #[serde(rename = "mute")]
    Mute,
    #[serde(rename = "solo")]
    Solo,
    #[serde(rename = "recordArmed")]
    RecordArmed,
    #[serde(rename = "monitor")]
    Monitor,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChannelLabel {
    pub channel: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChannelColor {
    pub channel: String,
    pub argb: i32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TransportSet {
    pub tempo: Option<f64>,
    pub position: Option<TimePoint>,
    #[serde(rename = "loop")]
    pub looping: Option<bool>,
    pub precount: Option<bool>,
    pub preroll: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum TimePoint {
    Seconds(f64),
    Bars(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TransportAction {
    pub action: TransportButton,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum TransportButton {
    Play,
    Stop,
    Record,
    ReturnToZero,
    Rewind,
    Forward,
    LoopStart,
    LoopEnd,
    #[serde(rename = "toggleLoop", alias = "loop")]
    Loop,
    #[serde(rename = "toggleClick", alias = "click")]
    Click,
    #[serde(rename = "togglePrecount", alias = "precount")]
    Precount,
    #[serde(rename = "togglePreroll", alias = "preroll")]
    Preroll,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LoopSet {
    pub start: TimePoint,
    pub end: TimePoint,
    pub enabled: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AddTrack {
    #[serde(rename = "type")]
    pub kind: TrackKind,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum TrackKind {
    AudioMono,
    AudioStereo,
    Instrument,
    Folder,
    Automation,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SelectTrack {
    pub name: String,
    pub exclusive: Option<bool>,
    pub media_type: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CommandQuery {
    pub filter: Option<String>,
    pub with_state: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Command {
    pub category: String,
    pub name: String,
    pub args: Option<serde_json::Map<String, Value>>,
    pub check_only: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TrackTask {
    pub ops: Vec<TrackEdit>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(
    tag = "op",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum TrackEdit {
    Probe {
        channel: Option<String>,
    },
    Route {
        channel: String,
        to: String,
    },
    Folder {
        folder: String,
        tracks: Vec<String>,
        create: Option<bool>,
    },
    RenameEvents {
        track: String,
        name: String,
        numbered: Option<bool>,
    },
    AddPlugin {
        channel: String,
        plugin: String,
        #[serde(
            default,
            deserialize_with = "supplied_optional_string",
            skip_serializing_if = "Option::is_none"
        )]
        #[schemars(with = "String", length(min = 1, max = 256))]
        class_id: Option<String>,
    },
    AddMixFx {
        channel: String,
        plugin: String,
    },
    AddFxSend {
        channel: String,
        plugin: String,
    },
    AddAudioTrack {
        name: String,
        format: String,
    },
    AddInstrumentTrack {
        instrument: String,
        name: Option<String>,
        #[serde(
            default,
            deserialize_with = "supplied_optional_string",
            skip_serializing_if = "Option::is_none"
        )]
        #[schemars(with = "String", length(min = 1, max = 256))]
        class_id: Option<String>,
    },
    MoveTrack {
        track: String,
        before: Option<String>,
        after: Option<String>,
    },
    /// Delete the plug-in in an insert slot, numbered from 0 as `inserts` lists them, when its name matches.
    RemoveInsert {
        channel: String,
        #[schemars(range(max = 15))]
        slot: u32,
        plugin: String,
    },
    /// Delete a send, numbered from 0 as `sends` lists them, when its destination label matches.
    RemoveSend {
        channel: String,
        #[schemars(range(max = 7))]
        index: u32,
        to: String,
    },
    /// Move a track or folder, with its contents, to a position among a folder's direct children.
    MoveToFolder {
        track: String,
        folder: String,
        #[schemars(range(max = 4095))]
        index: u32,
    },
    Events {
        track: String,
    },
    EditEvent {
        track: String,
        event: Value,
        to: Option<f64>,
        to_track: Option<String>,
        gain_db: Option<f64>,
        add_gain_db: Option<f64>,
        fade_in: Option<f64>,
        fade_out: Option<f64>,
    },
    SelectEvent {
        track: String,
        event: Value,
    },
    FocusTrack {
        track: String,
    },
    Sections {},
    AddSection {
        name: String,
        start: f64,
        end: f64,
    },
    EditSection {
        section: Value,
        name: Option<String>,
        start: Option<f64>,
        end: Option<f64>,
        remove: Option<bool>,
    },
    SelectSection {
        section: Value,
    },
    Markers {},
    RenameMarker {
        marker: Value,
        name: String,
    },
    Signatures {
        at: Option<Vec<f64>>,
    },
    CreatePart {
        track: String,
        start: f64,
        end: f64,
        name: Option<String>,
        #[serde(default)]
        notes: Vec<Note>,
    },
    AddNotes {
        track: String,
        part: Option<Value>,
        notes: Vec<Note>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Note {
    pub pitch: u8,
    pub beat: f64,
    pub length: f64,
    pub velocity: Option<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EditNotes {
    pub track: String,
    pub ops: Vec<NoteEdit>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MidiProgramPartAdd {
    pub track: String,
    pub expected_instance: String,
    pub instrument: Option<MidiProgramInstrument>,
    #[schemars(range(min = 0, max = 127))]
    pub bank_msb: u8,
    #[schemars(range(min = 0, max = 127))]
    pub bank_lsb: u8,
    #[schemars(range(min = 0, max = 127))]
    pub program: u8,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum MidiProgramInstrument {
    One,
    #[serde(rename = "twin_2")]
    Twin2,
    #[default]
    #[serde(rename = "twin_3")]
    Twin3,
}

impl MidiProgramInstrument {
    pub fn class_uid(self) -> &'static str {
        match self {
            Self::One => "9240FC40-10CD-45A0-B7DA-CECADDC2E97A",
            Self::Twin2 => "3E1E04C5-8250-42D1-B34E-D3F6779D00D2",
            Self::Twin3 => "91AF218E-111A-44CB-ABFE-F7CB065FF157",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "op", rename_all = "camelCase", deny_unknown_fields)]
pub enum NoteEdit {
    Transpose {
        semitones: i16,
        filter: Option<NoteFilter>,
    },
    Velocity {
        set: Option<u8>,
        add: Option<i16>,
        filter: Option<NoteFilter>,
    },
    Move {
        beats: f64,
        filter: Option<NoteFilter>,
    },
    Length {
        set: Option<f64>,
        scale: Option<f64>,
        filter: Option<NoteFilter>,
    },
    Quantize {
        grid: f64,
        strength: Option<f64>,
        filter: Option<NoteFilter>,
    },
    Delete {
        filter: NoteFilter,
    },
    Add {
        notes: Vec<Note>,
    },
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NoteFilter {
    pub pitch: Option<u8>,
    pub pitches: Option<Vec<u8>>,
    pub from: Option<f64>,
    pub to: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AddMarker {
    pub position: TimePoint,
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DeleteMarker {
    pub number: Option<u32>,
    pub position: Option<TimePoint>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SelectEvents {
    pub tracks: Option<Vec<String>>,
    pub track: Option<String>,
    pub all: Option<bool>,
    pub clear: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Save {
    pub new_version: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Steps {
    pub steps: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Request {
    #[serde(flatten)]
    pub operation: Operation,
    pub expected_document: Option<String>,
}

impl Operation {
    pub fn from_parts(name: &str, args: Value) -> Result<Self, OperationError> {
        serde_json::from_value(json!({"operation":name,"args":args}))
            .map_err(|e| OperationError::new("invalid_argument", e.to_string()))
    }

    pub fn wire(&self) -> (String, Value) {
        let value = serde_json::to_value(self).expect("operation serialization");
        let name = value["operation"].as_str().unwrap().to_owned();
        let mut args = value["args"].clone();
        remove_nulls(&mut args);
        match self {
            Self::TrackTask(task) => {
                // Older EditTasks ignore extra fields on the name-only tags.
                let wire_ops = args["ops"].as_array_mut().expect("serialized track edits");
                for (op, wire_op) in task.ops.iter().zip(wire_ops) {
                    match op {
                        TrackEdit::AddPlugin {
                            class_id: Some(_), ..
                        } => {
                            wire_op["op"] = json!("addPluginByClass");
                        }
                        TrackEdit::AddInstrumentTrack {
                            class_id: Some(_), ..
                        } => {
                            wire_op["op"] = json!("addInstrumentTrackByClass");
                        }
                        _ => {}
                    }
                }
            }
            Self::ChorderLearningSet(change) => {
                args["change"] =
                    serde_json::to_value(&change.change).expect("closed learning change");
            }
            Self::SetPluginParam(_) => {
                args.as_object_mut().unwrap().remove("readback");
            }
            Self::Serum2PresetApply(_) => {
                let args = args.as_object_mut().unwrap();
                args.remove("path");
                args.remove("expected_sha256");
            }
            Self::SetTransport(transport) => {
                if let Some(position) = &transport.position {
                    args.as_object_mut().unwrap().remove("position");
                    match position {
                        TimePoint::Seconds(seconds) => args["positionSeconds"] = json!(seconds),
                        TimePoint::Bars(bars) => args["positionBars"] = json!(bars),
                    }
                }
            }
            Self::SetLoop(loop_set) => {
                args.as_object_mut().unwrap().remove("enabled");
                if let Some(enabled) = loop_set.enabled {
                    args["enable"] = json!(enabled);
                }
            }
            Self::AddMarker(marker) => {
                args.as_object_mut().unwrap().remove("position");
                if let TimePoint::Seconds(seconds) = marker.position {
                    args["seconds"] = json!(seconds);
                }
            }
            Self::DeleteMarker(marker) => {
                args.as_object_mut().unwrap().remove("position");
                if let Some(TimePoint::Seconds(seconds)) = marker.position {
                    args["seconds"] = json!(seconds);
                }
            }
            Self::SelectEvents(selection) => {
                args.as_object_mut().unwrap().remove("clear");
                if let Some(clear) = selection.clear {
                    args["none"] = json!(clear);
                }
            }
            _ => {}
        }
        (name, args)
    }

    pub fn is_read_only(&self) -> bool {
        match self {
            Self::Ping(_)
            | Self::Context(_)
            | Self::HostProbe(_)
            | Self::Song(_)
            | Self::Tracks(_)
            | Self::TrackEventInput(_)
            | Self::TrackFormats(_)
            | Self::Channels(_)
            | Self::Panner(_)
            | Self::Splitters(_)
            | Self::Meters(_)
            | Self::Notes(_)
            | Self::Plugins(_)
            | Self::PluginCatalog(_)
            | Self::Inserts(_)
            | Self::Sends(_)
            | Self::ScopeSidechainAssignmentGet(_)
            | Self::ScopeHeldCaptureGet(_)
            | Self::PluginParams(_)
            | Self::PluginMultiChildParameters(_)
            | Self::PluginChoices(_)
            | Self::PluginParameterDetails(_)
            | Self::ChorderLearningGet(_)
            | Self::ChorderChordsGet(_)
            | Self::ChorderAudition(ChorderAudition::Status { .. })
            | Self::PluginParameterFormat(_)
            | Self::PluginParameterDigest(_)
            | Self::PluginModels(_)
            | Self::PluginInspect(_)
            | Self::ListCommands(_) => true,
            Self::PluginState(p) => {
                matches!(
                    p.action,
                    PluginStateAction::InspectRumbleSerialization
                        | PluginStateAction::ReadRumbleState
                        | PluginStateAction::ReadMustangState
                        | PluginStateAction::ReadRumbleParameters
                        | PluginStateAction::ReadRumbleNamedParameters
                )
            }
            Self::Command(command) => command.check_only == Some(true),
            Self::Metronome(settings) => {
                settings.click.is_none()
                    && settings.precount.is_none()
                    && settings.preroll.is_none()
                    && settings.precount_bars.is_none()
            }
            Self::Takes(takes) => matches!(takes.action, TakeAction::List),
            Self::PluginPresets(_) => self.inspects_cv_preset_settings(),
            _ => false,
        }
    }

    pub(crate) fn inspects_cv_preset_settings(&self) -> bool {
        matches!(self, Self::PluginPresets(args) if matches!(args.action, PluginPresetAction::InspectCvPresetSettings))
    }

    pub(crate) fn applies_cv_preset_settings(&self) -> bool {
        matches!(self, Self::PluginPresets(args) if matches!(args.action, PluginPresetAction::ApplyCvPresetSettings))
    }

    pub(crate) fn inspects_impact_outputs(&self) -> bool {
        matches!(self, Self::PluginInspect(args) if matches!(args.node_scope, Some(NodeScope::ImpactOutputs)))
    }

    pub fn requires_explicit_document(&self) -> bool {
        let level = match self {
            Self::PluginParams(p) => matches!(p.source, Some(ParameterSource::LevelMeter)),
            Self::PluginChoices(p) => matches!(p.source, Some(ParameterSource::LevelMeter)),
            Self::PluginParameterFormat(p) => matches!(p.source, ParameterSource::LevelMeter),
            Self::SetPluginParam(p) => matches!(p.source, Some(ParameterSource::LevelMeter)),
            _ => false,
        };
        level
            || self.inspects_cv_preset_settings()
            || self.applies_cv_preset_settings()
            || self.inspects_impact_outputs()
            || matches!(self, Self::PluginAction(p) if matches!(p.action, PluginButtonAction::ClearChorderSelected))
            || matches!(self, Self::PluginInspect(p) if matches!(p.node_scope, Some(NodeScope::CvPorts | NodeScope::CvPortParameters | NodeScope::CvPresetTarget)))
            || matches!(self, Self::PluginState(p) if matches!(p.action, PluginStateAction::InspectRumbleSerialization | PluginStateAction::ReadRumbleState
                        | PluginStateAction::ReadMustangState
                        | PluginStateAction::ReadRumbleParameters
                        | PluginStateAction::ReadRumbleNamedParameters))
            || matches!(
                self,
                Self::InsertSlotRemove(_)
                    | Self::ChorderLearningGet(_)
                    | Self::ChorderLearningSet(_)
                    | Self::ChorderChordsGet(_)
                    | Self::ChorderAudition(_)
                    | Self::PluginMultiChildParameters(_)
                    | Self::PluginMultiChildFilterEnvSet(_)
                    | Self::PluginMultiAddMaiTai(_)
                    | Self::ExternalPortMenu(_)
                    | Self::ExternalStereoSendSet(_)
                    | Self::Serum2PresetApply(_)
                    | Self::Serum2EventInputSet(_)
                    | Self::TrackEventInput(_)
                    | Self::ScopeSidechainAssignmentGet(_)
                    | Self::ScopeHeldCaptureGet(_)
            )
    }

    pub fn validate(&self) -> Result<(), OperationError> {
        let level_target = match self {
            Self::PluginParams(p) if matches!(p.source, Some(ParameterSource::LevelMeter)) => {
                Some((p.plugin.as_deref(), p.expected_instance.as_deref()))
            }
            Self::PluginChoices(p) if matches!(p.source, Some(ParameterSource::LevelMeter)) => {
                Some((p.plugin.as_deref(), p.expected_instance.as_deref()))
            }
            Self::PluginParameterFormat(p) if matches!(p.source, ParameterSource::LevelMeter) => {
                Some((Some(p.plugin.as_str()), Some(p.expected_instance.as_str())))
            }
            Self::SetPluginParam(p) if matches!(p.source, Some(ParameterSource::LevelMeter)) => {
                Some((Some(p.plugin.as_str()), p.expected_instance.as_deref()))
            }
            Self::PluginInspect(p) if matches!(p.source, Some(ParameterSource::LevelMeter)) => {
                return Err(invalid(
                    "level_meter is available only for registered settings access",
                ));
            }
            Self::PluginParameterDetails(p) if matches!(p.source, ParameterSource::LevelMeter) => {
                return Err(invalid(
                    "level_meter does not extend the read-only descriptor API",
                ));
            }
            _ => None,
        };
        if let Some((plugin, instance)) = level_target {
            if plugin != Some("Level Meter")
                || instance.is_none_or(|s| s == "00000000-0000-0000-0000-000000000000")
            {
                return Err(invalid(
                    "level_meter requires Level Meter and expected_instance",
                ));
            }
        }
        if let Self::SetPluginParam(p) = self {
            if matches!(p.source, Some(ParameterSource::LevelMeter))
                && (p.value.is_none()
                    || p.normalized.is_some()
                    || p.text.is_some()
                    || p.float_bits.is_some()
                    || p.edit_lifecycle.is_some())
            {
                return Err(invalid("level_meter writes require a raw Integer value"));
            }
        }
        let (_, args) = self.wire();
        if serde_json::to_vec(&args).is_ok_and(|v| v.len() > 900_000) {
            return Err(invalid("Operation arguments exceed the supported size"));
        }
        match self {
            Self::Panner(p) if p.channel.trim().is_empty() => {
                return Err(invalid(
                    "A channel name is required for standard panner access",
                ));
            }
            Self::SetPanner(p) if p.channel.trim().is_empty() || !p.value.is_finite() => {
                return Err(invalid(
                    "A channel name and finite raw panner value are required",
                ));
            }
            Self::Serum2EventInputSet(change) => {
                validate_instance_uid(Some(&change.expected_instance))?;
                if change.expected_instance == "00000000-0000-0000-0000-000000000000"
                    || change.track.trim().is_empty()
                    || change.track.len() > 256
                    || change.track.chars().any(char::is_control)
                    || !(1..=16).contains(&change.expected_event_input)
                    || !(1..=16).contains(&change.event_input)
                    || change.expected_event_input == change.event_input
                {
                    return Err(invalid(
                        "Supply an exact Music track and instance with distinct Event Inputs from 1 to 16",
                    ));
                }
            }
            Self::TrackEventInput(query)
                if query.track.trim().is_empty()
                    || query.track.len() > 256
                    || query.track.chars().any(char::is_control) =>
            {
                return Err(invalid(
                    "Track name must contain 1 to 256 UTF-8 bytes without control characters",
                ));
            }
            Self::ScopeSidechainAssignmentRemove(query) => {
                validate_scope_target(
                    &query.source_channel,
                    &query.scope_channel,
                    &query.expected_instance,
                )?;
                validate_scope_uid(&query.expected_send, "Send")?;
            }
            Self::ScopeHeldCaptureGet(query) => {
                if !valid_scope_channel_name(&query.scope_channel) {
                    return Err(invalid(
                        "Scope capture requires a bounded audio channel name",
                    ));
                }
                validate_scope_uid(&query.expected_instance, "Scope instance")?;
                if let Some(page) = &query.page {
                    if page.offset >= 80_000 {
                        return Err(invalid("Scope page offset is outside the supported range"));
                    }
                    match page.expected_capture_sha256.as_deref() {
                        Some(digest)
                            if digest.len() == 64
                                && digest.bytes().all(|byte| {
                                    byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)
                                }) => {}
                        None if page.offset == 0 => {}
                        _ => {
                            return Err(invalid(
                                "Scope continuation requires the lowercase SHA-256 from the first page",
                            ));
                        }
                    }
                }
            }
            Self::ScopeSidechainAssignmentGet(query)
            | Self::ScopeSidechainAssignmentCreate(query) => {
                validate_scope_target(
                    &query.source_channel,
                    &query.scope_channel,
                    &query.expected_instance,
                )?;
            }
            Self::Splitters(query) => validate_splitter_name(&query.channel, "channel")?,
            Self::SetSplitter(change) => {
                for (name, value) in [
                    ("channel", &change.channel),
                    ("node", &change.node),
                    ("label", &change.label),
                ] {
                    validate_splitter_name(value, name)?;
                }
                if change.node.contains('/') {
                    return Err(invalid("Splitter node must be a child name without /"));
                }
                if !change.value.is_finite() {
                    return Err(invalid("Splitter value must be a finite raw number"));
                }
                let integer_range = match change.param {
                    SplitterParam::NumOutputs => Some((2.0, 5.0)),
                    SplitterParam::SplitMode => Some((0.0, 2.0)),
                    SplitterParam::Mute1
                    | SplitterParam::Mute2
                    | SplitterParam::Mute3
                    | SplitterParam::Mute4
                    | SplitterParam::Mute5 => Some((0.0, 1.0)),
                    _ => None,
                };
                if let Some((min, max)) = integer_range
                    && (change.value.fract() != 0.0 || !(min..=max).contains(&change.value))
                {
                    return Err(invalid(format!(
                        "Splitter count, mode or mute value must be an integer from {min} to {max}"
                    )));
                }
            }
            Self::SetInsertBypass(p) => {
                validate_instance_uid(p.expected_instance.as_deref())?;
                if matches!(p.slot, InsertSlot::All(_)) && p.expected_instance.is_some() {
                    return Err(invalid(
                        "An instance guard applies to one insert slot, not the entire rack",
                    ));
                }
                if let InsertSlot::Index(index) = p.slot
                    && (index >= 16
                        || p.plugin
                            .as_deref()
                            .is_none_or(|name| name.trim().is_empty()))
                {
                    return Err(invalid(
                        "A slot from 0 to 15 and expected plugin class or instance are required",
                    ));
                }
            }
            Self::EditChorderAutofill(p) => {
                validate_splitter_name(&p.track, "track")?;
                validate_instance_uid(Some(&p.expected_instance))?;
                if p.slot >= 16
                    || p.expected_instance == "00000000-0000-0000-0000-000000000000"
                    || p.expected_instance
                        .bytes()
                        .any(|byte| byte.is_ascii_lowercase())
                {
                    return Err(invalid(
                        "Chorder Auto Fill requires slot 0..15 and a nonzero canonical native instance",
                    ));
                }
            }
            Self::ChorderLearningGet(p) => {
                validate_chorder_target(&p.track, p.slot, &p.expected_instance)?;
            }
            Self::ExternalStereoSendSet(p) => {
                validate_splitter_name(&p.channel, "channel")?;
                validate_instance_uid(Some(&p.expected_instance))?;
                if p.slot > 15
                    || p.expected_current == p.destination
                    || p.expected_instance == "00000000-0000-0000-0000-000000000000"
                    || p.expected_instance.bytes().any(|b| b.is_ascii_lowercase())
                {
                    return Err(invalid(
                        "Stereo Send requires slot 0..15, a canonical nonzero instance, and distinct current and destination routes",
                    ));
                }
            }
            Self::ExternalPortMenu(p) => {
                validate_splitter_name(&p.channel, "channel")?;
                validate_instance_uid(Some(&p.expected_instance))?;
                if p.slot > 15
                    || (p.include_check_only
                        && (!p.provenance
                            || p.plugin != "External Effect Stereo"
                            || !matches!(p.port, ExternalPort::Send)))
                    || (p.provenance
                        && (p.plugin != "External Effect Stereo"
                            || !matches!(p.port, ExternalPort::Send)))
                    || !matches!(
                        p.plugin.as_str(),
                        "External Effect Mono" | "External Effect Stereo"
                    )
                    || p.expected_instance == "00000000-0000-0000-0000-000000000000"
                    || p.expected_instance.bytes().any(|b| b.is_ascii_lowercase())
                {
                    return Err(invalid(
                        "External menus require an exact External Effect plugin, slot 0..15 and a canonical nonzero native instance",
                    ));
                }
            }
            Self::ChorderChordsGet(p) => {
                validate_chorder_target(&p.track, p.slot, &p.expected_instance)?;
                if p.offset > 127 || !(1..=16).contains(&p.limit) {
                    return Err(invalid(
                        "Chorder chord pages require offset 0..127 and limit 1..16",
                    ));
                }
            }
            Self::ChorderAudition(ChorderAudition::Prepare {
                track,
                slot,
                expected_instance,
            }) => validate_chorder_target(track, *slot, expected_instance)?,
            Self::ChorderAudition(
                ChorderAudition::Play { permit } | ChorderAudition::Status { permit },
            ) => {
                if !uuid::Uuid::parse_str(permit)
                    .is_ok_and(|id| id.get_version_num() == 4 && id.to_string() == *permit)
                {
                    return Err(invalid(
                        "Chorder audition requires a canonical owner-issued permit",
                    ));
                }
            }
            Self::ChorderLearningSet(p) => {
                validate_chorder_target(&p.track, p.slot, &p.expected_instance)?;
                let valid_pitch = match &p.change {
                    ChorderLearningChange::LearnMode { .. } => true,
                    ChorderLearningChange::InputPitch { pitch } => {
                        pitch.0.is_none_or(|value| value <= 127)
                    }
                    ChorderLearningChange::ChordNote {
                        expected_input_pitch,
                        output_pitch,
                        ..
                    } => expected_input_pitch.0 <= 127 && output_pitch.0 <= 127,
                };
                if !valid_pitch {
                    return Err(invalid(
                        "Chorder learning pitches must be MIDI 0..127, or null only for input_pitch",
                    ));
                }
            }
            Self::SetPluginParam(p) => {
                validate_instance_uid(p.expected_instance.as_deref())?;
                if p.readback == Some(true)
                    && (!matches!(
                        p.source,
                        Some(ParameterSource::Dsp | ParameterSource::Controller)
                    ) || p
                        .expected_instance
                        .as_deref()
                        .is_none_or(|id| id == "00000000-0000-0000-0000-000000000000")
                        || p.edit_lifecycle.is_some()
                        || p.param.trim().is_empty()
                        || p.param.encode_utf16().count() > 512
                        || p.param.contains('\0'))
                {
                    return Err(invalid(
                        "Readback requires an explicit dsp or controller source, an expected instance, and a canonical parameter name",
                    ));
                }
                if p.edit_lifecycle.is_some()
                    && (!matches!(p.source, Some(ParameterSource::Dsp))
                        || p.expected_instance.is_none()
                        || !matches!(p.value, Some(0.0 | 1.0))
                        || p.normalized.is_some()
                        || p.text.is_some()
                        || p.float_bits.is_some()
                        || p.param.is_empty()
                        || p.param.encode_utf16().count() > 512
                        || p.param.contains('\0'))
                {
                    return Err(invalid(
                        "Native user edit requires explicit dsp, expected_instance and one raw 0 or 1 value",
                    ));
                }
                if p.plugin.trim().is_empty() {
                    return Err(invalid(
                        "An expected plugin class or instance name is required",
                    ));
                }
                validate_plugin_target(
                    p.channel.as_deref(),
                    p.slot,
                    p.kind.as_ref(),
                    p.track.as_deref(),
                )?;
                if usize::from(p.value.is_some())
                    + usize::from(p.normalized.is_some())
                    + usize::from(p.text.is_some())
                    + usize::from(p.float_bits.is_some())
                    != 1
                {
                    return Err(invalid(
                        "Specify exactly one of value, normalized, text, or float_bits",
                    ));
                }
                if let Some(bits) = &p.float_bits {
                    let valid = bits.len() == 16
                        && bits.bytes().all(|byte| byte.is_ascii_hexdigit())
                        && u64::from_str_radix(bits, 16)
                            .is_ok_and(|raw| f64::from_bits(raw).is_finite());
                    if !valid || p.source.is_none() {
                        return Err(invalid(
                            "float_bits requires 16 finite f64 hexadecimal digits and an explicit native source",
                        ));
                    }
                }
                if p.normalized
                    .is_some_and(|v| !v.is_finite() || !(0.0..=1.0).contains(&v))
                    || p.value
                        .is_some_and(|v| !v.is_finite() || v.abs() > 9_007_199_254_740_991.0)
                {
                    return Err(invalid("Parameter value is outside its supported range"));
                }
            }
            Self::PluginEditorOpen(p) => {
                if p.plugin.trim().is_empty() {
                    return Err(invalid(
                        "An expected plugin class or instance name is required",
                    ));
                }
                validate_plugin_target(
                    p.channel.as_deref(),
                    p.slot,
                    p.kind.as_ref(),
                    p.track.as_deref(),
                )?;
            }
            Self::PluginAction(p) => {
                validate_instance_uid(Some(&p.expected_instance))?;
                validate_plugin_target(
                    p.channel.as_deref(),
                    p.slot,
                    p.kind.as_ref(),
                    p.track.as_deref(),
                )?;
                if p.plugin.trim().is_empty() {
                    return Err(invalid("An expected plugin class or instance is required"));
                }
                match (&p.action, &p.chorder_guard) {
                    (PluginButtonAction::ClearChorderSelected, Some(guard))
                        if p.plugin == "Chorder"
                            && matches!(p.kind, Some(PluginKind::NoteEffect))
                            && p.channel.is_none() =>
                    {
                        validate_chorder_target(
                            p.track
                                .as_deref()
                                .ok_or_else(|| invalid("Chorder Clear requires a track"))?,
                            p.slot
                                .ok_or_else(|| invalid("Chorder Clear requires a slot"))?,
                            &p.expected_instance,
                        )?;
                        if guard.expected_model_sha256.len() != 64
                            || !guard
                                .expected_model_sha256
                                .bytes()
                                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
                        {
                            return Err(invalid(
                                "Chorder Clear requires the lowercase model SHA-256",
                            ));
                        }
                    }
                    (PluginButtonAction::ClearChorderSelected, _) => {
                        return Err(invalid(
                            "Chorder Clear requires the exact Note FX target and an input and model guard",
                        ));
                    }
                    (_, Some(_)) => {
                        return Err(invalid(
                            "A Chorder guard is only valid for Clear Chorder Selected",
                        ));
                    }
                    (_, None) => {}
                }
            }
            Self::PedalboardSlotSwap(p) => {
                validate_instance_uid(Some(&p.expected_instance))?;
                validate_plugin_target(Some(&p.channel), Some(p.slot), None, None)?;
                let labels = [&p.expected_first_model, &p.expected_second_model];
                let vacant = labels.map(|name| name == " - ");
                if !(1..=8).contains(&p.first_slot)
                    || !(1..=8).contains(&p.second_slot)
                    || p.first_slot == p.second_slot
                    || vacant == [true, true]
                    || labels.iter().any(|name| {
                        name.trim().is_empty()
                            || name.len() > 128
                            || name.chars().any(char::is_control)
                    })
                    || match p.expected_rack_sha256.as_deref() {
                        None => {
                            p.first_slot.abs_diff(p.second_slot) != 1
                                || labels[0] == labels[1]
                                || vacant.contains(&true)
                        }
                        Some(fingerprint) => {
                            fingerprint.len() != 64
                                || !fingerprint.bytes().all(|byte| {
                                    byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)
                                })
                        }
                    }
                {
                    return Err(invalid(
                        "Supply two distinct Pedalboard positions, exact model labels, and the required rack fingerprint",
                    ));
                }
            }
            Self::ImpactOutputSet(p) => {
                validate_instance_uid(Some(&p.expected_instance))?;
                if p.track.trim().is_empty()
                    || p.track.encode_utf16().count() > 256
                    || p.track.chars().any(char::is_control)
                    || !(1..32).contains(&p.output_index)
                    || p.output_name.trim().is_empty()
                    || p.output_name.encode_utf16().count() > 128
                    || p.output_name.chars().any(char::is_control)
                    || p.expected_active == p.active
                {
                    return Err(invalid(
                        "Supply an exact Impact track, output, and state change",
                    ));
                }
            }
            Self::PluginState(p) => {
                validate_instance_uid(Some(&p.expected_instance))?;
                validate_plugin_target(
                    p.channel.as_deref(),
                    p.slot,
                    p.kind.as_ref(),
                    p.track.as_deref(),
                )?;
                if p.plugin.trim().is_empty() {
                    return Err(invalid("An expected plugin class or instance is required"));
                }
                let valid_token = p.token.as_ref().is_some_and(|token| {
                    !token.is_empty()
                        && token.len() <= 128
                        && token.bytes().all(|byte| {
                            byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_'
                        })
                });
                match p.action {
                    PluginStateAction::InspectCvPortStructure
                        if p.token.is_none()
                            && p.channel.is_none()
                            && p.slot.is_none()
                            && matches!(p.kind, Some(PluginKind::Instrument))
                            && p.track.as_ref().is_some_and(|track| {
                                !track.trim().is_empty()
                                    && track.encode_utf16().count() <= 256
                                    && !track.chars().any(char::is_control)
                            })
                            && p.plugin == "CV Instrument"
                            && p.expected_instance != "00000000-0000-0000-0000-000000000000"
                            && !p
                                .expected_instance
                                .bytes()
                                .any(|byte| byte.is_ascii_lowercase()) => {}
                    PluginStateAction::InspectRumbleSerialization
                    | PluginStateAction::ReadRumbleState
                    | PluginStateAction::ReadRumbleParameters
                    | PluginStateAction::ReadRumbleNamedParameters
                        if p.token.is_none() && p.plugin == "Rumble Native" =>
                    {
                        if matches!(p.action, PluginStateAction::ReadRumbleNamedParameters)
                            && (p.expected_instance == "00000000-0000-0000-0000-000000000000"
                                || p.expected_instance.bytes().any(|b| b.is_ascii_lowercase()))
                        {
                            return Err(invalid(
                                "Named Rumble parameters require a nonzero canonical native instance",
                            ));
                        }
                        if matches!(
                            p.action,
                            PluginStateAction::ReadRumbleParameters
                                | PluginStateAction::ReadRumbleNamedParameters
                        ) && !matches!(p.kind, None | Some(PluginKind::Effect))
                        {
                            return Err(invalid("Rumble parameters require an effect target"));
                        }
                    }
                    PluginStateAction::ReadMustangState => {
                        if p.token.is_some()
                            || p.plugin != "Mustang Native"
                            || !matches!(p.kind, None | Some(PluginKind::Effect))
                            || p.expected_instance == "00000000-0000-0000-0000-000000000000"
                            || p.expected_instance
                                .bytes()
                                .any(|byte| byte.is_ascii_lowercase())
                        {
                            return Err(invalid(
                                "Mustang processor state requires an exact Mustang Native effect and canonical instance, with no token",
                            ));
                        }
                    }
                    PluginStateAction::Capture if p.token.is_none() => {}
                    PluginStateAction::Restore | PluginStateAction::Release if valid_token => {}
                    _ => {
                        return Err(invalid(
                            "Capture takes no token; restore and release require an issued state token",
                        ));
                    }
                }
            }
            Self::InsertSlotMove(p) => {
                if p.branch.is_some_and(|branch| branch > 1) {
                    return Err(invalid("The empty Splitter branch must be 0 or 1"));
                }
                validate_insert_graph_target(
                    &p.channel,
                    p.slot,
                    &p.plugin,
                    &p.expected_instance,
                    &p.expected_graph,
                    &[&p.source_node, &p.after_node, &p.following_node],
                )?;
            }
            Self::InsertSlotRemove(p) => {
                if p.expected_removed_instance == p.expected_instance {
                    return Err(invalid("The predecessor and removed effect must differ"));
                }
                validate_insert_graph_target(
                    &p.channel,
                    p.slot,
                    &p.plugin,
                    &p.expected_instance,
                    &p.expected_graph,
                    &[
                        &p.preceding_slot_node,
                        &p.removed_slot_node,
                        &p.following_slot_node,
                        &p.expected_removed_instance,
                    ],
                )?;
            }
            Self::InsertSplitterAdd(p) => {
                validate_insert_graph_target(
                    &p.channel,
                    p.slot,
                    &p.plugin,
                    &p.expected_instance,
                    &p.expected_graph,
                    &[&p.after_node, &p.following_node],
                )?;
            }
            Self::InsertSplitterRemove(p) => {
                let mut nodes: Vec<&str> = vec![
                    &p.splitter_node,
                    &p.merger_node,
                    &p.first_slot_node,
                    &p.second_slot_node,
                ];
                nodes.extend(
                    [
                        p.first_branch_tail_node.as_deref(),
                        p.second_branch_tail_node.as_deref(),
                    ]
                    .into_iter()
                    .flatten(),
                );
                if let Some(continuations) = &p.branch_continuations {
                    if p.first_branch_tail_node.is_some()
                        || p.second_branch_tail_node.is_some()
                        || !matches!(continuations.each_ref().map(Vec::len), [2, 0] | [0, 2])
                    {
                        return Err(invalid(
                            "Supply two ordered continuation nodes on exactly one branch without legacy tail fields",
                        ));
                    }
                    nodes.extend(continuations.iter().flatten().map(String::as_str));
                }
                validate_insert_graph_target(
                    &p.channel,
                    p.slot,
                    &p.plugin,
                    &p.expected_instance,
                    &p.expected_graph,
                    &nodes,
                )?;
            }
            Self::InsertSplitterRemoveEmptyNested(p) => {
                if p.slot != 0 || p.plugin != "Mixtool" {
                    return Err(invalid(
                        "Empty nested Splitter removal requires Mixtool in insert slot 0",
                    ));
                }
                validate_insert_graph_target(
                    &p.channel,
                    p.slot,
                    &p.plugin,
                    &p.expected_instance,
                    &p.expected_graph,
                    &[
                        &p.splitter_node,
                        &p.merger_node,
                        &p.predecessor_slot_node,
                        &p.successor_merger_node,
                    ],
                )?;
            }
            Self::InsertSplitterRemoveOneLaneNested(p) => {
                if p.slot != 0 || p.plugin != "Mixtool" {
                    return Err(invalid(
                        "One-lane nested Splitter removal requires Mixtool in insert slot 0",
                    ));
                }
                validate_insert_graph_target(
                    &p.channel,
                    p.slot,
                    &p.plugin,
                    &p.expected_instance,
                    &p.expected_graph,
                    &[
                        &p.splitter_node,
                        &p.merger_node,
                        &p.predecessor_slot_node,
                        &p.successor_merger_node,
                        &p.occupied_slot_node,
                    ],
                )?;
            }
            Self::InsertChainState(p) => {
                if p.include_routing.is_some()
                    && !matches!(p.action, InsertChainStateAction::Capture)
                {
                    return Err(invalid(
                        "include_routing applies only to insert-chain capture",
                    ));
                }
                if p.channel.trim().is_empty()
                    || p.channel.encode_utf16().count() > 256
                    || p.channel.chars().any(char::is_control)
                {
                    return Err(invalid(
                        "Insert-chain channel must contain 1 to 256 UTF-16 units without control characters",
                    ));
                }
                if p.expected_folder.as_ref().is_some_and(|uid| {
                    uid.len() != 36
                        || uid == "00000000-0000-0000-0000-000000000000"
                        || uid.bytes().enumerate().any(|(index, byte)| {
                            if [8, 13, 18, 23].contains(&index) {
                                byte != b'-'
                            } else {
                                !byte.is_ascii_digit() && !(b'A'..=b'F').contains(&byte)
                            }
                        })
                }) {
                    return Err(invalid(
                        "expected_folder must be a canonical nonzero uppercase native UUID",
                    ));
                }
                let issued_token = p.token.as_ref().is_some_and(|token| {
                    token.len() == 64
                        && token
                            .bytes()
                            .all(|byte| byte.is_ascii_digit() || (b'A'..=b'F').contains(&byte))
                });
                match p.action {
                    InsertChainStateAction::Capture if p.token.is_none() => {}
                    InsertChainStateAction::Restore | InsertChainStateAction::Release
                        if issued_token => {}
                    _ => {
                        return Err(invalid(
                            "Capture forbids a token; restore and release require an issued uppercase 64-hex token",
                        ));
                    }
                }
            }
            Self::Serum2PresetApply(p) => {
                validate_instance_uid(Some(&p.expected_instance))?;
                p.validate()?;
            }
            Self::FabfilterPresetApply(p) => {
                use crate::fabfilter::Product;
                validate_instance_uid(Some(&p.expected_instance))?;
                let bounded = |value: &str| {
                    !value.trim().is_empty()
                        && value.encode_utf16().count() <= 256
                        && !value.chars().any(char::is_control)
                };
                let target_matches = match p.product {
                    Product::Micro
                    | Product::ProC2
                    | Product::ProDS
                    | Product::ProG
                    | Product::ProL
                    | Product::ProL2
                    | Product::ProMB
                    | Product::ProQ2
                    | Product::ProQ3
                    | Product::ProQ4
                    | Product::ProC3
                    | Product::ProR
                    | Product::ProR2
                    | Product::Saturn
                    | Product::Saturn2
                    | Product::Simplon
                    | Product::Timeless2
                    | Product::Timeless3
                    | Product::Volcano2
                    | Product::Volcano3 => {
                        p.channel.as_deref().is_some_and(bounded)
                            && p.slot.is_some_and(|slot| slot < 16)
                            && p.track.is_none()
                    }
                    Product::One | Product::Twin2 | Product::Twin3 => {
                        p.track.as_deref().is_some_and(bounded)
                            && p.channel.is_none()
                            && p.slot.is_none()
                    }
                };
                if !target_matches
                    || p.expected_instance == "00000000-0000-0000-0000-000000000000"
                    || p.expected_instance
                        .bytes()
                        .any(|byte| byte.is_ascii_lowercase())
                    || p.index >= 16_384
                    || p.expected_catalog.len() != 64
                    || !p
                        .expected_catalog
                        .bytes()
                        .all(|byte| byte.is_ascii_hexdigit())
                {
                    return Err(invalid(
                        "An exact FabFilter target and catalog index with its 64-digit digest are required",
                    ));
                }
            }
            Self::PluginPresets(p) => {
                validate_instance_uid(Some(&p.expected_instance))?;
                validate_plugin_target(
                    p.channel.as_deref(),
                    p.slot,
                    p.kind.as_ref(),
                    p.track.as_deref(),
                )?;
                if p.plugin.trim().is_empty() {
                    return Err(invalid("An expected plugin class or instance is required"));
                }
                if p.catalog_token.as_ref().is_some_and(|token| {
                    token.len() != 64
                        || !token
                            .bytes()
                            .all(|byte| byte.is_ascii_digit() || (b'A'..=b'F').contains(&byte))
                }) {
                    return Err(invalid(
                        "Use the issued uppercase hexadecimal catalog token",
                    ));
                }
                let valid = match p.action {
                    PluginPresetAction::List => {
                        p.index.is_none()
                            && p.offset.is_none_or(|offset| offset <= 4096)
                            && p.limit.is_none_or(|limit| (1..=64).contains(&limit))
                    }
                    PluginPresetAction::Apply => {
                        p.catalog_token.is_some()
                            && p.index.is_some_and(|index| index < 4096)
                            && p.offset.is_none()
                            && p.limit.is_none()
                    }
                    PluginPresetAction::InspectCvPresetSettings
                    | PluginPresetAction::ApplyCvPresetSettings => {
                        matches!(p.kind, Some(PluginKind::Instrument))
                            && p.plugin == "CV Instrument"
                            && p.channel.is_none()
                            && p.track.as_ref().is_some_and(|track| {
                                !track.trim().is_empty()
                                    && track.len() <= 512
                                    && !track.chars().any(char::is_control)
                            })
                            && p.expected_instance != "00000000-0000-0000-0000-000000000000"
                            && p.catalog_token.is_some()
                            && p.index.is_some_and(|index| index < 4096)
                            && p.offset.is_none()
                            && p.limit.is_none()
                    }
                    PluginPresetAction::Release => {
                        p.catalog_token.is_some()
                            && p.index.is_none()
                            && p.offset.is_none()
                            && p.limit.is_none()
                    }
                };
                if !valid {
                    return Err(invalid(
                        "List takes a bounded page. Apply and CV settings actions require an issued token and index. CV settings actions require the exact CV Instrument track and instance. Release takes only the catalog token.",
                    ));
                }
            }
            Self::PluginParams(p) | Self::PluginInspect(p) => {
                if p.include_context.is_some() && !matches!(self, Self::PluginInspect(_)) {
                    return Err(invalid("Context observations apply only to plugin_inspect"));
                }
                if p.include_context == Some(true)
                    && (!matches!(
                        p.kind,
                        Some(PluginKind::Instrument | PluginKind::NoteEffect)
                    ) || p.track.as_ref().is_none_or(|name| {
                        name.trim().is_empty()
                            || name.len() > 512
                            || name.chars().any(char::is_control)
                    }) || p.plugin.as_ref().is_none_or(|name| {
                        name.trim().is_empty()
                            || name.len() > 512
                            || name.chars().any(char::is_control)
                    }) || p
                        .expected_instance
                        .as_deref()
                        .is_none_or(|uid| uid == "00000000-0000-0000-0000-000000000000")
                        || !matches!(
                            p.source,
                            Some(ParameterSource::Dsp | ParameterSource::Controller)
                        )
                        || p.include_nodes == Some(true)
                        || p.node_scope.is_some())
                {
                    return Err(invalid(
                        "Context observations require a bound Music target, explicit provider and no node inventory",
                    ));
                }
                if (p.include_nodes.is_some() || p.node_scope.is_some())
                    && !matches!(self, Self::PluginInspect(_))
                {
                    return Err(invalid(
                        "Node inventory options apply only to plugin_inspect",
                    ));
                }
                if p.node_scope.is_some() && p.include_nodes != Some(true) {
                    return Err(invalid("node_scope requires include_nodes=true"));
                }
                if matches!(p.node_scope, Some(NodeScope::PluginController))
                    && (p.expected_instance.is_none()
                        || p.plugin.as_ref().is_none_or(|name| name.trim().is_empty()))
                {
                    return Err(invalid(
                        "Plugin controller inspection requires an expected plugin and native instance",
                    ));
                }
                if matches!(
                    p.node_scope,
                    Some(
                        NodeScope::CvPorts
                            | NodeScope::CvPortParameters
                            | NodeScope::CvPresetTarget
                    )
                ) && (!matches!(p.kind, Some(PluginKind::Instrument))
                    || p.plugin.as_deref() != Some("CV Instrument")
                    || p.track.as_ref().is_none_or(|name| {
                        name.trim().is_empty()
                            || name.len() > 512
                            || name.chars().any(char::is_control)
                    })
                    || !matches!(p.source, Some(ParameterSource::Dsp))
                    || p.expected_instance
                        .as_deref()
                        .is_none_or(|uid| uid == "00000000-0000-0000-0000-000000000000")
                    || p.include_context == Some(true))
                {
                    return Err(invalid(
                        "CV node inspection requires exact CV Instrument, instrument kind, dsp source, expected_instance and no context inventory",
                    ));
                }
                if matches!(
                    p.node_scope,
                    Some(NodeScope::CvPortParameters | NodeScope::CvPresetTarget)
                ) && (!p.names.is_empty() || p.offset.is_some() || p.limit.is_some())
                {
                    return Err(invalid(
                        "this CV node scope does not accept names or pagination",
                    ));
                }
                if matches!(p.node_scope, Some(NodeScope::ImpactOutputs))
                    && (!matches!(p.kind, Some(PluginKind::Instrument))
                        || p.plugin.as_deref() != Some("Impact")
                        || p.track.as_ref().is_none_or(|name| {
                            name.trim().is_empty()
                                || name.len() > 512
                                || name.chars().any(char::is_control)
                        })
                        || !matches!(p.source, Some(ParameterSource::Dsp))
                        || p.expected_instance
                            .as_deref()
                            .is_none_or(|uid| uid == "00000000-0000-0000-0000-000000000000")
                        || p.channel.is_some()
                        || p.include_context == Some(true)
                        || !p.names.is_empty()
                        || p.offset.is_some()
                        || p.limit.is_some())
                {
                    return Err(invalid(
                        "Impact output inspection requires exact Impact, instrument kind, track, dsp source and expected_instance without names, paging or fixture context",
                    ));
                }
                validate_instance_uid(p.expected_instance.as_deref())?;
                validate_plugin_target(
                    p.channel.as_deref(),
                    p.slot,
                    p.kind.as_ref(),
                    p.track.as_deref(),
                )?;
                if p.names.len() > 10_000 {
                    return Err(invalid(
                        "At most 10,000 parameter names are supported per lookup",
                    ));
                }
                if p.limit.is_some_and(|limit| !(1..=128).contains(&limit))
                    || p.offset.is_some_and(|offset| offset > 1_000_000)
                {
                    return Err(invalid(
                        "Native parameter pages require offset 0..1000000 and limit 1..128",
                    ));
                }
                if !p.names.is_empty() && (p.offset.is_some() || p.limit.is_some()) {
                    return Err(invalid(
                        "Pagination applies only when parameter names is empty",
                    ));
                }
            }
            Self::PluginMultiAddMaiTai(query) => {
                if query.track.trim().is_empty()
                    || query.track.encode_utf16().count() > 512
                    || query.track.chars().any(char::is_control)
                {
                    return Err(invalid(
                        "Multi Instrument insertion requires a bounded Music track name",
                    ));
                }
                let ids = [
                    query.expected_instance.as_str(),
                    query.expected_folder.as_str(),
                    query.expected_graph.as_str(),
                    query.expected_child_slot.as_str(),
                    query.expected_child_instance.as_str(),
                ];
                for (index, id) in ids.iter().copied().enumerate() {
                    validate_instance_uid(Some(id))?;
                    if id == "00000000-0000-0000-0000-000000000000"
                        || id.bytes().any(|byte| byte.is_ascii_lowercase())
                        || ids[..index].contains(&id)
                    {
                        return Err(invalid(
                            "Multi Instrument insertion requires distinct canonical nonzero UUIDs",
                        ));
                    }
                }
            }
            Self::PluginMultiChildParameters(query) => {
                validate_multi_child_target(
                    &query.track,
                    [
                        &query.expected_instance,
                        &query.expected_child_slot,
                        &query.expected_child_instance,
                    ],
                )?;
                if query.offset.is_some_and(|offset| offset > 1_000_000)
                    || query.limit.is_some_and(|limit| !(1..=128).contains(&limit))
                {
                    return Err(invalid(
                        "Native parameter pages require offset 0..1000000 and limit 1..128",
                    ));
                }
            }
            Self::PluginMultiChildFilterEnvSet(change) => {
                validate_multi_child_target(
                    &change.track,
                    [
                        &change.expected_instance,
                        &change.expected_child_slot,
                        &change.expected_child_instance,
                    ],
                )?;
                let amount = |bits: &str| {
                    if bits.len() != 16 || !bits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                        return None;
                    }
                    let raw = u64::from_str_radix(bits, 16).ok()?;
                    (0.0..=10000.0)
                        .contains(&f64::from_bits(raw))
                        .then_some(raw)
                };
                match (
                    amount(&change.expected_float_bits),
                    amount(&change.float_bits),
                ) {
                    (Some(expected), Some(desired)) if expected != desired => {}
                    _ => {
                        return Err(invalid(
                            "Filter Env requires two distinct Float64 bit strings with finite values in 0..10000",
                        ));
                    }
                }
            }
            Self::PluginParameterDetails(p) => {
                validate_plugin_target(
                    p.channel.as_deref(),
                    p.slot,
                    p.kind.as_ref(),
                    p.track.as_deref(),
                )?;
                validate_instance_uid(Some(&p.expected_instance))?;
                if p.plugin.trim().is_empty()
                    || p.param.trim().is_empty()
                    || p.param.len() > 512
                    || p.param.contains('\0')
                    || matches!(p.source, ParameterSource::Auto)
                {
                    return Err(invalid(
                        "Use an expected plugin, bounded parameter name and explicit dsp or controller source",
                    ));
                }
                if p.compare_gui
                    && (p.plugin != "Chorder"
                        || p.param != "chorder.autofill"
                        || !matches!(p.source, ParameterSource::Dsp)
                        || p.expected_instance == "00000000-0000-0000-0000-000000000000"
                        || p.expected_instance
                            .bytes()
                            .any(|byte| byte.is_ascii_lowercase()))
                {
                    return Err(invalid(
                        "GUI comparison requires Chorder chorder.autofill with source dsp",
                    ));
                }
            }
            Self::PluginParameterFormat(p) => {
                validate_plugin_target(
                    p.channel.as_deref(),
                    p.slot,
                    p.kind.as_ref(),
                    p.track.as_deref(),
                )?;
                validate_instance_uid(Some(&p.expected_instance))?;
                if p.plugin.trim().is_empty()
                    || p.param.trim().is_empty()
                    || p.param.len() > 512
                    || p.param.contains('\0')
                    || matches!(p.source, ParameterSource::Auto)
                    || !(1..=32).contains(&p.values.len())
                    || p.values
                        .iter()
                        .any(|value| !value.is_finite() || value.abs() > 9_007_199_254_740_991.0)
                {
                    return Err(invalid(
                        "Use an expected plugin, bounded parameter, explicit dsp or controller source and 1..32 finite values within the JSON numeric bound",
                    ));
                }
            }
            Self::PluginParameterDigest(p) => {
                validate_plugin_target(
                    p.channel.as_deref(),
                    p.slot,
                    p.kind.as_ref(),
                    p.track.as_deref(),
                )?;
                validate_instance_uid(Some(&p.expected_instance))?;
                if p.plugin.trim().is_empty() {
                    return Err(invalid("An expected plugin class or instance is required"));
                }
            }
            Self::PluginModels(p) => {
                validate_plugin_target(
                    p.channel.as_deref(),
                    p.slot,
                    p.kind.as_ref(),
                    p.track.as_deref(),
                )?;
                validate_instance_uid(Some(&p.expected_instance))?;
                if p.plugin.trim().is_empty()
                    || p.expected_instance == "00000000-0000-0000-0000-000000000000"
                    || p.expected_instance
                        .bytes()
                        .any(|byte| byte.is_ascii_lowercase())
                    || p.offset.is_some_and(|offset| offset > 4096)
                    || p.limit.is_some_and(|limit| !(1..=32).contains(&limit))
                {
                    return Err(invalid(
                        "Model lists require an expected plugin, canonical nonzero native instance, offset 0..4096 and limit 1..32",
                    ));
                }
            }
            Self::PluginChoices(p) => {
                validate_plugin_target(
                    p.channel.as_deref(),
                    p.slot,
                    p.kind.as_ref(),
                    p.track.as_deref(),
                )?;
                validate_instance_uid(p.expected_instance.as_deref())?;
                if p.param.is_empty()
                    || p.param.len() > 512
                    || p.param.contains('\0')
                    || p.limit.is_some_and(|limit| !(1..=128).contains(&limit))
                    || p.offset.is_some_and(|offset| offset > 1_000_000)
                {
                    return Err(invalid(
                        "A bounded parameter name and native page are required",
                    ));
                }
            }
            Self::SetChannel(c) => match c.field {
                ChannelField::Volume => validate_number(&c.value, 0.0, 16.0)?,
                ChannelField::Pan => validate_number(&c.value, 0.0, 1.0)?,
                _ => {
                    if !c.value.is_boolean() && !matches!(c.value.as_u64(), Some(0 | 1)) {
                        return Err(invalid("Channel switches accept a boolean or 0/1"));
                    }
                }
            },
            Self::SetSend(send) => {
                if send
                    .level
                    .is_some_and(|v| !v.is_finite() || !(0.0..=1.0).contains(&v))
                {
                    return Err(invalid("Send level must be normalized 0..1"));
                }
            }
            Self::Metronome(settings)
                if settings
                    .precount_bars
                    .is_some_and(|v| !(1..=16).contains(&v)) =>
            {
                return Err(invalid("Precount bars must be 1..16"));
            }
            Self::AddMarker(marker) => {
                if matches!(marker.position, TimePoint::Bars(_)) || marker.name.is_some() {
                    return Err(invalid(
                        "Marker creation currently takes seconds. Rename through a renameMarker track task.",
                    ));
                }
            }
            Self::DeleteMarker(marker) => {
                if marker.number.is_some() == marker.position.is_some()
                    || matches!(marker.position, Some(TimePoint::Bars(_)))
                {
                    return Err(invalid(
                        "Delete marker requires exactly one number or seconds position",
                    ));
                }
            }
            Self::SetTransport(t) => {
                if t.tempo
                    .is_some_and(|v| !v.is_finite() || !(10.0..=999.0).contains(&v))
                {
                    return Err(invalid("Tempo must be between 10 and 999 BPM"));
                }
                if let Some(TimePoint::Seconds(value)) = &t.position
                    && (!value.is_finite() || *value < 0.0)
                {
                    return Err(invalid("Position must be nonnegative seconds"));
                }
            }
            Self::TrackTask(task) if task.ops.is_empty() || task.ops.len() > 100 => {
                return Err(invalid("Track tasks require between 1 and 100 operations"));
            }
            Self::MidiProgramPartAdd(change) => {
                validate_instance_uid(Some(&change.expected_instance))?;
                if change.track.trim().is_empty()
                    || change.track.len() > 256
                    || change.track.chars().any(char::is_control)
                    || change.expected_instance == "00000000-0000-0000-0000-000000000000"
                    || change
                        .expected_instance
                        .bytes()
                        .any(|byte| byte.is_ascii_lowercase())
                    || [change.bank_msb, change.bank_lsb, change.program]
                        .into_iter()
                        .any(|value| value > 127)
                {
                    return Err(invalid(
                        "MIDI program parts require an exact track, a canonical native instance and MIDI values in 0..127",
                    ));
                }
            }
            Self::EditNotes(task) if task.ops.is_empty() || task.ops.len() > 100 => {
                return Err(invalid("Note edits require between 1 and 100 operations"));
            }
            Self::Undo(s) | Self::Redo(s) if s.steps.is_some_and(|v| v == 0 || v > 50) => {
                return Err(invalid("Undo or redo steps must be between 1 and 50"));
            }
            _ => {}
        }
        if let Self::TrackTask(task) = self {
            for op in &task.ops {
                match op {
                    TrackEdit::AddPlugin {
                        class_id: Some(id), ..
                    }
                    | TrackEdit::AddInstrumentTrack {
                        class_id: Some(id), ..
                    } => {
                        if id.is_empty()
                            || id.len() > 256
                            || id.chars().any(|c| c.is_whitespace() || c.is_control())
                        {
                            return Err(invalid(
                                "Plugin classId must contain 1 to 256 UTF-8 bytes without whitespace or control characters",
                            ));
                        }
                    }
                    TrackEdit::AddAudioTrack { name, format } => {
                        for (field, value) in [("name", name), ("format", format)] {
                            if value.trim().is_empty()
                                || value.len() > 256
                                || value.chars().any(char::is_control)
                            {
                                return Err(invalid(format!(
                                    "Audio track {field} must contain 1 to 256 UTF-8 bytes without control characters"
                                )));
                            }
                        }
                    }
                    TrackEdit::CreatePart {
                        start, end, notes, ..
                    } => {
                        if !start.is_finite() || !end.is_finite() || *start < 0.0 || *end <= *start
                        {
                            return Err(invalid(
                                "Part start/end must be finite seconds with end greater than start",
                            ));
                        }
                        validate_notes(notes)?;
                    }
                    TrackEdit::AddNotes { notes, .. } => validate_notes(notes)?,
                    TrackEdit::RemoveInsert {
                        channel,
                        slot,
                        plugin,
                    } => {
                        validate_names(&[("channel", channel), ("plugin", plugin)])?;
                        if *slot > 15 {
                            return Err(invalid("Insert slot must be between 0 and 15"));
                        }
                    }
                    TrackEdit::RemoveSend { channel, index, to } => {
                        validate_names(&[("channel", channel), ("to", to)])?;
                        if *index > 7 {
                            return Err(invalid("Send index must be between 0 and 7"));
                        }
                    }
                    TrackEdit::MoveToFolder {
                        track,
                        folder,
                        index,
                    } => {
                        validate_names(&[("track", track), ("folder", folder)])?;
                        if *index > 4095 {
                            return Err(invalid("Folder position must be between 0 and 4095"));
                        }
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }
}

fn validate_names(fields: &[(&str, &String)]) -> Result<(), OperationError> {
    for (field, value) in fields {
        if value.trim().is_empty() || value.len() > 256 || value.chars().any(char::is_control) {
            return Err(invalid(format!(
                "Track edit {field} must contain 1 to 256 UTF-8 bytes without control characters"
            )));
        }
    }
    Ok(())
}

fn validate_scope_target(
    source: &str,
    receiver: &str,
    instance: &str,
) -> Result<(), OperationError> {
    if !valid_scope_channel_name(source)
        || !valid_scope_channel_name(receiver)
        || source == receiver
    {
        return Err(invalid(
            "Scope assignment requires two distinct, bounded audio channel names",
        ));
    }
    validate_scope_uid(instance, "Scope instance")
}

fn valid_scope_channel_name(name: &str) -> bool {
    !name.trim().is_empty() && name.len() <= 256 && !name.chars().any(char::is_control)
}

fn validate_scope_uid(value: &str, name: &str) -> Result<(), OperationError> {
    validate_instance_uid(Some(value))?;
    if value == "00000000-0000-0000-0000-000000000000"
        || value.bytes().any(|byte| byte.is_ascii_lowercase())
    {
        return Err(invalid(format!("{name} requires a nonzero canonical UUID")));
    }
    Ok(())
}

fn validate_splitter_name(value: &str, field: &str) -> Result<(), OperationError> {
    if value.trim().is_empty() || value.len() > 256 || value.chars().any(char::is_control) {
        return Err(invalid(format!(
            "Splitter {field} must contain 1 to 256 UTF-8 bytes without control characters"
        )));
    }
    Ok(())
}

fn validate_chorder_target(track: &str, slot: u32, instance: &str) -> Result<(), OperationError> {
    validate_splitter_name(track, "track")?;
    validate_instance_uid(Some(instance))?;
    if slot >= 16
        || instance == "00000000-0000-0000-0000-000000000000"
        || instance.bytes().any(|byte| byte.is_ascii_lowercase())
    {
        return Err(invalid(
            "Chorder controls require slot 0..15 and a nonzero canonical native instance",
        ));
    }
    Ok(())
}

fn validate_instance_uid(uid: Option<&str>) -> Result<(), OperationError> {
    if let Some(uid) = uid
        && (uid.len() != 36
            || uid.bytes().enumerate().any(|(i, b)| {
                if [8, 13, 18, 23].contains(&i) {
                    b != b'-'
                } else {
                    !b.is_ascii_hexdigit()
                }
            }))
    {
        return Err(invalid("expected_instance must be a native instance UUID"));
    }
    Ok(())
}

fn validate_insert_graph_target(
    channel: &str,
    slot: u32,
    effect: &str,
    instance: &str,
    graph: &str,
    nodes: &[&str],
) -> Result<(), OperationError> {
    validate_plugin_target(Some(channel), Some(slot), None, None)?;
    if [channel, effect].into_iter().any(|name| {
        name.trim().is_empty()
            || name.encode_utf16().count() > 256
            || name.chars().any(char::is_control)
    }) {
        return Err(invalid("An exact channel and effect name are required"));
    }
    for uuid in [instance, graph].into_iter().chain(nodes.iter().copied()) {
        validate_instance_uid(Some(uuid))?;
        if uuid == "00000000-0000-0000-0000-000000000000"
            || uuid.bytes().any(|byte| byte.is_ascii_lowercase())
        {
            return Err(invalid(
                "Insert graph edits require canonical nonzero UUIDs",
            ));
        }
    }
    if nodes
        .iter()
        .enumerate()
        .any(|(index, node)| nodes[..index].contains(node))
    {
        return Err(invalid("Insert graph nodes must differ"));
    }
    Ok(())
}

fn validate_multi_child_target(track: &str, uids: [&str; 3]) -> Result<(), OperationError> {
    if track.trim().is_empty() || track.len() > 512 || track.chars().any(char::is_control) {
        return Err(invalid("An exact Multi Instrument track name is required"));
    }
    for (index, uid) in uids.iter().enumerate() {
        if validate_instance_uid(Some(uid)).is_err()
            || *uid == "00000000-0000-0000-0000-000000000000"
            || uid.bytes().any(|b| b.is_ascii_lowercase())
            || uids[..index].contains(uid)
        {
            return Err(invalid(
                "Multi Instrument, child slot and child Device require three distinct nonzero canonical native UUIDs",
            ));
        }
    }
    Ok(())
}

fn validate_plugin_target(
    channel: Option<&str>,
    slot: Option<u32>,
    kind: Option<&PluginKind>,
    track: Option<&str>,
) -> Result<(), OperationError> {
    if matches!(kind, Some(PluginKind::Instrument | PluginKind::NoteEffect)) {
        if track.is_none_or(str::is_empty) {
            return Err(invalid(
                "Instrument or note-effect parameter access requires track",
            ));
        }
        if matches!(kind, Some(PluginKind::Instrument)) && slot.is_some_and(|v| v != 0) {
            return Err(invalid("The focused instrument supports only slot 0"));
        }
        if matches!(kind, Some(PluginKind::NoteEffect)) && slot.is_some_and(|v| v >= 16) {
            return Err(invalid("Note-effect slots must be between 0 and 15"));
        }
    } else if matches!(kind, Some(PluginKind::MixFx | PluginKind::Panner)) {
        if channel.is_none_or(str::is_empty) {
            return Err(invalid(
                "Mix FX or panner parameter access requires channel",
            ));
        }
        if slot.is_some_and(|v| v != 0) {
            return Err(invalid(
                "The native Mix FX rack or panner supports only slot 0",
            ));
        }
    } else if channel.is_none_or(str::is_empty) || slot.is_none_or(|v| v >= 16) {
        return Err(invalid(
            "Insert access requires channel and an explicit slot from 0 to 15",
        ));
    }
    Ok(())
}

fn validate_notes(notes: &[Note]) -> Result<(), OperationError> {
    if notes.len() > 10_000 {
        return Err(invalid("At most 10,000 notes are supported in one batch"));
    }
    for note in notes {
        if note.pitch > 127
            || !note.beat.is_finite()
            || note.beat < 0.0
            || !note.length.is_finite()
            || note.length <= 0.0
            || note.velocity.is_some_and(|v| v == 0 || v > 127)
        {
            return Err(invalid(
                "Notes need MIDI pitch 0..127, velocity 1..127, nonnegative beat and positive length",
            ));
        }
    }
    Ok(())
}

fn validate_number(value: &Value, min: f64, max: f64) -> Result<(), OperationError> {
    if value
        .as_f64()
        .is_none_or(|v| !v.is_finite() || v < min || v > max)
    {
        return Err(invalid(format!("Value must be between {min} and {max}")));
    }
    Ok(())
}

fn invalid(message: impl Into<String>) -> OperationError {
    OperationError::new("invalid_argument", message)
}

fn remove_nulls(value: &mut Value) {
    match value {
        Value::Object(object) => {
            object.retain(|_, v| !v.is_null());
            object.values_mut().for_each(remove_nulls);
        }
        Value::Array(array) => array.iter_mut().for_each(remove_nulls),
        _ => {}
    }
}

pub(crate) fn cv_structure_schema(schema: &mut Value) {
    schema["allOf"] = json!([{"if":{"properties":{"action":{"const":"inspect_cv_port_structure"}},"required":["action"]},
        "then":{"required":["kind","track","plugin","expected_instance"],"properties":{"kind":{"const":"instrument"},"plugin":{"const":"CV Instrument"},"track":{"type":"string","minLength":1,"maxLength":256,"pattern":"\\S"}},
        "not":{"anyOf":[{"required":["channel"]},{"required":["slot"]},{"required":["token"]}]}}}]);
}
pub fn schema() -> Value {
    let mut schema =
        serde_json::to_value(schemars::schema_for!(Request)).expect("operation schema");
    cv_structure_schema(&mut schema["$defs"]["PluginState"]);
    schema["allOf"] = json!([
        {"if":{"properties":{"operation":{"enum":["pluginState","plugin_state"]},"args":{"properties":{"action":{"const":"inspect_cv_port_structure"}},"required":["action"]}},"required":["operation","args"]},"then":{"required":["expected_document"],"properties":{"expected_document":{"type":"string","minLength":1,"pattern":"\\S"}}}},
        {"if":{"properties":{"operation":{"enum":["pluginMultiAddMaiTai","plugin_multi_add_mai_tai"]}},"required":["operation"]},
            "then":{"required":["expected_document"],"properties":{"expected_document":{"type":"string","minLength":1,"pattern":"\\S"}}}},
        {"if":{"properties":{"operation":{"enum":["pluginMultiChildParameters","plugin_multi_child_parameters"]}},"required":["operation"]},
            "then":{"required":["expected_document"],"properties":{"expected_document":{"type":"string","minLength":1,"pattern":"\\S"}}}},
        {"if":{"properties":{"operation":{"enum":["pluginMultiChildFilterEnvSet","plugin_multi_child_filter_env_set"]}},"required":["operation"]},
            "then":{"required":["expected_document"],"properties":{"expected_document":{"type":"string","minLength":1,"pattern":"\\S"}}}},
        {"if":{"properties":{"operation":{"enum":["scopeHeldCaptureGet","scope_held_capture_get"]}},"required":["operation"]},
            "then":{"required":["expected_document"],"properties":{"expected_document":{"type":"string","minLength":1,"pattern":"\\S"}}}}
    ]);
    schema
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multi_child_filter_env_requires_a_document_and_distinct_bounded_bits() {
        let args = json!({
            "track": "Multi Fixture",
            "expected_instance": "AAAAAAAA-AAAA-4AAA-8AAA-AAAAAAAAAAAA",
            "child_slot": "Inst02",
            "expected_child_slot": "BBBBBBBB-BBBB-4BBB-8BBB-BBBBBBBBBBBB",
            "expected_child_instance": "CCCCCCCC-CCCC-4CCC-8CCC-CCCCCCCCCCCC",
            "expected_float_bits": "40b549fe36300000",
            "float_bits": "40B38BA513300000"
        });
        let parse = |args| Operation::from_parts("plugin_multi_child_filter_env_set", args);
        let mut request = Request {
            operation: parse(args.clone()).unwrap(),
            expected_document: None,
        };
        assert!(!request.operation.is_read_only());
        assert!(request.operation.requires_explicit_document());
        assert_eq!(
            request.operation.wire(),
            ("pluginMultiChildFilterEnvSet".into(), args.clone())
        );
        assert_eq!(
            crate::runtime::validate_request(&request).unwrap_err().code,
            "missing_precondition"
        );
        request.expected_document = Some("live-document".into());
        assert!(crate::runtime::validate_request(&request).is_ok());

        for (field, invalid) in [
            ("child_slot", json!("Inst03")),
            (
                "expected_child_slot",
                args["expected_child_instance"].clone(),
            ),
            ("expected_float_bits", json!(5)),
            ("expected_float_bits", json!("7FF8000000000000")),
            ("float_bits", json!("7FF0000000000000")),
            ("float_bits", json!("BFF0000000000000")),
            ("float_bits", json!("40C3880000000001")),
            ("float_bits", json!("40B549FE36300000")),
            ("float_bits", json!("0X00000000000000")),
            ("param", json!("filter.cutoff")),
        ] {
            let mut invalid_args = args.clone();
            invalid_args[field] = invalid;
            assert!(
                parse(invalid_args).and_then(|op| op.validate()).is_err(),
                "{field}"
            );
        }
    }

    #[test]
    fn splitter_removal_checks_ordered_continuation_shape_and_distinct_nodes() {
        let head = "EEEEEEEE-EEEE-4EEE-8EEE-EEEEEEEEEEEE";
        let middle = "12345678-1234-4AAB-8ABC-AABBCCDDEEFF";
        let end = "33445566-1122-4ACC-8DEE-0123456789AB";
        let args = json!({
            "channel": "Scratch", "slot": 0, "plugin": "Mixtool",
            "expected_instance": "AAAAAAAA-AAAA-4AAA-8AAA-AAAAAAAAAAAA",
            "expected_graph": "BBBBBBBB-BBBB-4BBB-8BBB-BBBBBBBBBBBB",
            "splitter_node": "CCCCCCCC-CCCC-4CCC-8CCC-CCCCCCCCCCCC",
            "merger_node": "DDDDDDDD-DDDD-4DDD-8DDD-DDDDDDDDDDDD",
            "first_slot_node": head, "second_slot_node": "FFFFFFFF-FFFF-4FFF-8FFF-FFFFFFFFFFFF"
        });
        for valid in [json!([[], [middle, end]]), json!([[middle, end], []])] {
            let mut request = args.clone();
            request["branch_continuations"] = valid.clone();
            let decoded = Operation::from_parts("insert_splitter_remove", request).unwrap();
            assert!(decoded.validate().is_ok());
            assert_eq!(decoded.wire().1["branch_continuations"], valid);
        }
        for invalid in [
            json!([[], []]),
            json!([[middle], [end]]),
            json!([[middle, end], [head]]),
            json!([[], [head, end]]),
            json!([[], [middle, middle]]),
        ] {
            let mut request = args.clone();
            request["branch_continuations"] = invalid;
            assert!(
                Operation::from_parts("insert_splitter_remove", request)
                    .unwrap()
                    .validate()
                    .is_err()
            );
        }
        let mut mixed = args;
        mixed["branch_continuations"] = json!([[], [middle, end]]);
        mixed["first_branch_tail_node"] = json!("99AA88BB-77CC-4DDE-8FFE-0123456789AB");
        assert!(
            Operation::from_parts("insert_splitter_remove", mixed)
                .unwrap()
                .validate()
                .is_err()
        );
    }

    #[test]
    fn multi_add_mai_tai_requires_a_track_distinct_owners_and_an_explicit_document() {
        let args = json!({
            "track": "Selected music track",
            "expected_instance": "AAAAAAAA-AAAA-4AAA-8AAA-AAAAAAAAAAAA",
            "expected_folder": "BBBBBBBB-BBBB-4BBB-8BBB-BBBBBBBBBBBB",
            "expected_graph": "CCCCCCCC-CCCC-4CCC-8CCC-CCCCCCCCCCCC",
            "expected_child_slot": "DDDDDDDD-DDDD-4DDD-8DDD-DDDDDDDDDDDD",
            "expected_child_instance": "EEEEEEEE-EEEE-4EEE-8EEE-EEEEEEEEEEEE"
        });
        let valid = Operation::from_parts("plugin_multi_add_mai_tai", args.clone()).unwrap();
        assert!(!valid.is_read_only());
        assert!(valid.requires_explicit_document());
        assert!(valid.validate().is_ok());
        assert_eq!(valid.wire(), ("pluginMultiAddMaiTai".into(), args.clone()));
        for (field, value) in [
            ("track", json!(" ")),
            ("expected_graph", args["expected_folder"].clone()),
            (
                "expected_folder",
                json!("BBBBBBBB-BBBB-4BBB-8BBB-bbbbbbbbbbbb"),
            ),
            (
                "expected_child_slot",
                json!("00000000-0000-0000-0000-000000000000"),
            ),
        ] {
            let mut invalid = args.clone();
            invalid[field] = value;
            assert!(
                Operation::from_parts("pluginMultiAddMaiTai", invalid)
                    .unwrap()
                    .validate()
                    .is_err()
            );
        }
        let mut extra = args;
        extra["class_id"] = json!(extra["expected_instance"]);
        assert!(Operation::from_parts("pluginMultiAddMaiTai", extra).is_err());
    }

    #[test]
    fn multi_child_dsp_pages_require_a_document_and_distinct_exact_ids() {
        let mut args = json!({
            "track": "Multi Fixture",
            "expected_instance": "AAAAAAAA-AAAA-4AAA-8AAA-AAAAAAAAAAAA",
            "child_slot": "Inst01",
            "expected_child_slot": "BBBBBBBB-BBBB-4BBB-8BBB-BBBBBBBBBBBB",
            "expected_child_instance": "CCCCCCCC-CCCC-4CCC-8CCC-CCCCCCCCCCCC"
        });
        for slot in ["Inst01", "Inst02"] {
            args["child_slot"] = json!(slot);
            if slot == "Inst02" {
                args["expected_child_slot"] = json!("DDDDDDDD-DDDD-4DDD-8DDD-DDDDDDDDDDDD");
                args["expected_child_instance"] = json!("EEEEEEEE-EEEE-4EEE-8EEE-EEEEEEEEEEEE");
                args["offset"] = json!(64);
                args["limit"] = json!(128);
            }
            let mut request: Request = serde_json::from_value(json!({
                "operation":"plugin_multi_child_parameters", "args":args
            }))
            .unwrap();
            assert!(request.operation.is_read_only());
            assert_eq!(
                request.operation.wire(),
                ("pluginMultiChildParameters".into(), args.clone())
            );
            for document in [None, Some("  ".into())] {
                request.expected_document = document;
                assert_eq!(
                    crate::runtime::validate_request(&request).unwrap_err().code,
                    "missing_precondition"
                );
            }
            request.expected_document = Some("current".into());
            assert!(crate::runtime::validate_request(&request).is_ok());
        }

        for (key, invalid_value) in [
            ("track", json!(" \t")),
            (
                "expected_instance",
                json!("00000000-0000-0000-0000-000000000000"),
            ),
            (
                "expected_child_slot",
                json!("bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb"),
            ),
            ("expected_child_slot", args["expected_instance"].clone()),
            (
                "expected_child_instance",
                args["expected_child_slot"].clone(),
            ),
            ("expected_child_instance", json!("short")),
            ("child_slot", json!("Inst03")),
            ("child_slot", json!("Instruments/Inst01")),
            ("offset", json!(1_000_001)),
            ("limit", json!(0)),
            ("limit", json!(129)),
            ("source", json!("controller")),
            ("value", json!(1)),
        ] {
            let mut invalid = args.clone();
            invalid[key] = invalid_value;
            let error = Operation::from_parts("pluginMultiChildParameters", invalid)
                .and_then(|op| op.validate())
                .unwrap_err();
            assert_eq!(error.code, "invalid_argument", "{key}");
        }
    }

    #[test]
    fn pedalboard_exchange_requires_adjacent_occupied_models_and_exact_fields() {
        let valid = json!({
            "channel":"Scratch", "slot":0,
            "expected_instance":"12345678-1234-1234-1234-123456789ABC",
            "first_slot":7, "second_slot":8,
            "expected_first_model":"Compressor", "expected_second_model":"Reverb",
        });
        let operation = Operation::from_parts("pedalboard_slot_swap", valid.clone()).unwrap();
        assert!(operation.validate().is_ok());
        assert_eq!(operation.wire().0, "pedalboardSlotSwap");
        assert!(operation.wire().1.get("expected_rack_sha256").is_none());
        for (field, value) in [
            ("first_slot", json!(0)),
            ("first_slot", json!(6)),
            ("first_slot", json!(8)),
            ("expected_first_model", json!("Reverb")),
            ("expected_second_model", json!("")),
            ("expected_second_model", json!(" - ")),
            ("operation_address", json!(1)),
        ] {
            let mut invalid = valid.clone();
            invalid[field] = value;
            assert!(
                Operation::from_parts("pedalboard_slot_swap", invalid)
                    .and_then(|op| op.validate())
                    .is_err()
            );
        }
    }

    #[test]
    fn pedalboard_extended_exchange_requires_a_well_formed_fingerprint() {
        let fingerprint = "ab".repeat(32);
        let mut args = json!({
            "channel":"Scratch", "slot":0, "expected_instance":"12345678-1234-1234-1234-123456789ABC",
            "first_slot":1, "second_slot":3, "expected_first_model":"Compressor",
            "expected_second_model":"Compressor", "expected_rack_sha256":fingerprint,
        });
        for label in ["Compressor", "Reverb", " - "] {
            args["expected_second_model"] = json!(label);
            let operation = Operation::from_parts("pedalboard_slot_swap", args.clone()).unwrap();
            assert!(operation.validate().is_ok());
            assert_eq!(operation.wire().1["expected_rack_sha256"], fingerprint);
        }
        for value in [Value::Null, json!("a"), json!(fingerprint.to_uppercase())] {
            let mut refused = args.clone();
            refused["expected_rack_sha256"] = value;
            assert!(
                Operation::from_parts("pedalboard_slot_swap", refused)
                    .and_then(|operation| operation.validate())
                    .is_err()
            );
        }
        args["expected_first_model"] = json!(" - ");
        assert!(
            Operation::from_parts("pedalboard_slot_swap", args)
                .unwrap()
                .validate()
                .is_err()
        );
    }

    #[test]
    fn cv_structure_is_closed_mutating_and_requires_only_the_fixed_instrument_target() {
        let base = json!({"kind":"instrument","track":"Scratch","plugin":"CV Instrument","expected_instance":"12345678-1234-1234-1234-123456789ABC","action":"inspect_cv_port_structure"});
        let op = Operation::from_parts("plugin_state", base.clone()).unwrap();
        assert!(op.validate().is_ok());
        assert!(!op.is_read_only());
        for key in [
            "channel", "slot", "token", "source", "port", "name", "param", "tag", "index", "iid",
            "method", "path", "depth", "offset", "limit", "script",
        ] {
            for value in [Value::Null, json!(0), json!("unchecked")] {
                let mut bad = base.clone();
                bad[key] = value;
                assert!(Operation::from_parts("plugin_state", bad).is_err(), "{key}");
            }
        }
        for (key, value) in [
            ("kind", Value::Null),
            ("kind", json!("effect")),
            ("track", json!("  ")),
            ("track", json!("bad\0name")),
            ("plugin", json!("CV")),
            (
                "expected_instance",
                json!("00000000-0000-0000-0000-000000000000"),
            ),
            (
                "expected_instance",
                json!("12345678-1234-1234-1234-123456789abc"),
            ),
        ] {
            let mut bad = base.clone();
            bad[key] = value;
            assert!(
                Operation::from_parts("plugin_state", bad)
                    .map_or(true, |op| op.validate().is_err()),
                "{key}"
            );
        }
        let mut direct = match op {
            Operation::PluginState(q) => q,
            _ => unreachable!(),
        };
        direct.token = Some("unchecked".into());
        assert!(Operation::PluginState(direct).validate().is_err());
    }

    #[test]
    fn named_rumble_action_is_closed_readonly_and_requires_canonical_effect_target() {
        let base = serde_json::json!({"channel":"Scratch","slot":0,"plugin":"Rumble Native","expected_instance":"12345678-1234-1234-1234-123456789ABC","action":"read_rumble_named_parameters"});
        let operation = Operation::from_parts("plugin_state", base.clone()).unwrap();
        assert!(operation.validate().is_ok());
        assert!(operation.is_read_only());
        assert!(operation.requires_explicit_document());
        assert_eq!(operation.wire().1["action"], "read_rumble_named_parameters");
        for (field, replacement) in [
            ("kind", json!("instrument")),
            ("kind", json!("note_effect")),
            ("kind", json!("mix_fx")),
            ("kind", json!("panner")),
            ("plugin", json!("Other")),
            ("slot", json!(16)),
            ("slot", Value::Null),
            ("channel", Value::Null),
            ("token", json!("issued")),
            ("token", json!("")),
            (
                "expected_instance",
                json!("00000000-0000-0000-0000-000000000000"),
            ),
            (
                "expected_instance",
                json!("12345678-1234-1234-1234-123456789abc"),
            ),
            ("expected_instance", json!("12345678")),
        ] {
            let mut value = base.clone();
            value[field] = replacement;
            assert!(
                Operation::from_parts("plugin_state", value)
                    .unwrap()
                    .validate()
                    .is_err(),
                "{field}"
            );
        }
        for key in ["source", "name", "path", "bytes", "value", "script"] {
            let mut value = base.clone();
            value[key] = json!("PRIVATE");
            assert!(Operation::from_parts("plugin_state", value).is_err());
        }
    }

    #[test]
    fn level_settings_source_requires_explicit_document_target_and_raw_writes() {
        let target = json!({"channel":"Scratch","slot":0,"plugin":"Level Meter","source":"level_meter","expected_instance":"12345678-1234-1234-1234-123456789ABC"});
        for (name, extra) in [
            ("plugin_parameters", json!({"names":[]})),
            ("plugin_parameter_choices", json!({"param":"mode"})),
            (
                "plugin_parameter_format",
                json!({"param":"mode","values":[0,1]}),
            ),
            ("setPluginParam", json!({"param":"mode","value":1})),
        ] {
            let mut args = target.clone();
            args.as_object_mut()
                .unwrap()
                .extend(extra.as_object().unwrap().clone());
            let op = Operation::from_parts(name, args.clone()).unwrap();
            op.validate().unwrap();
            assert!(op.requires_explicit_document());
            for key in ["plugin", "expected_instance"] {
                let mut bad = args.clone();
                bad.as_object_mut().unwrap().remove(key);
                assert!(
                    Operation::from_parts(name, bad)
                        .and_then(|op| op.validate())
                        .is_err()
                );
            }
        }
        let mut args = target.clone();
        args["param"] = json!("mode");
        args["normalized"] = json!(1);
        assert!(
            Operation::from_parts("setPluginParam", args)
                .and_then(|op| op.validate())
                .is_err()
        );
        let schema = serde_json::to_value(schemars::schema_for!(ParameterSource)).unwrap();
        assert!(schema.to_string().contains("level_meter"));
    }

    #[test]
    fn chorder_learning_has_two_closed_typed_roles_and_required_nullable_pitch() {
        let target = json!({"track":"Scratch","slot":0,"expected_instance":"12345678-1234-1234-1234-123456789ABC"});
        let get = Operation::from_parts("chorder_learning_get", target.clone()).unwrap();
        get.validate().unwrap();
        assert!(get.is_read_only());
        assert!(get.requires_explicit_document());
        assert_eq!(get.wire(), ("chorderLearningGet".into(), target.clone()));
        for change in [
            json!({"kind":"learn_mode","enabled":false}),
            json!({"kind":"learn_mode","enabled":true}),
            json!({"kind":"input_pitch","pitch":null}),
            json!({"kind":"input_pitch","pitch":0}),
            json!({"kind":"input_pitch","pitch":127}),
        ] {
            let mut args = target.clone();
            args["change"] = change.clone();
            let set = Operation::from_parts("chorder_learning_set", args.clone()).unwrap();
            set.validate().unwrap();
            assert!(!set.is_read_only());
            assert!(set.requires_explicit_document());
            assert_eq!(set.wire(), ("chorderLearningSet".into(), args));
            assert_eq!(set.wire().1["change"], change);
        }
        for change in [
            json!({"kind":"input_pitch"}),
            json!({"kind":"input_pitch","pitch":-1}),
            json!({"kind":"input_pitch","pitch":128}),
            json!({"kind":"input_pitch","pitch":0.0}),
            json!({"kind":"input_pitch","pitch":true}),
            json!({"kind":"input_pitch","pitch":"0"}),
            json!({"kind":"input_pitch","pitch":null,"enabled":false}),
            json!({"kind":"learn_mode","enabled":0}),
            json!({"kind":"learn_mode","enabled":true,"pitch":0}),
            json!({"kind":"other","pitch":0}),
            json!({}),
        ] {
            let mut args = target.clone();
            args["change"] = change;
            assert!(Operation::from_parts("chorder_learning_set", args).is_err());
        }
    }

    #[test]
    fn chorder_chords_get_is_a_closed_bounded_read_with_explicit_document() {
        let args = json!({"track":"Scratch","slot":0,"expected_instance":"12345678-1234-1234-1234-123456789ABC","offset":0,"limit":16});
        let operation = Operation::from_parts("chorder_chords_get", args.clone()).unwrap();
        operation.validate().unwrap();
        assert!(operation.is_read_only());
        assert!(operation.requires_explicit_document());
        assert_eq!(operation.wire(), ("chorderChordsGet".into(), args.clone()));
        for (key, value) in [
            ("offset", json!(-1)),
            ("offset", json!(128)),
            ("offset", json!(0.5)),
            ("offset", json!(true)),
            ("limit", json!(0)),
            ("limit", json!(17)),
            ("limit", json!(1.5)),
            ("limit", json!(null)),
            ("slot", json!(16)),
            ("track", json!("")),
            (
                "expected_instance",
                json!("00000000-0000-0000-0000-000000000000"),
            ),
            ("path", json!("/unchecked")),
            ("xml", json!("<Attributes/>")),
            ("source", json!("dsp")),
        ] {
            let mut bad = args.clone();
            bad[key] = value;
            assert!(
                Operation::from_parts("chorder_chords_get", bad)
                    .and_then(|operation| operation.validate())
                    .is_err()
            );
        }
        for key in ["track", "slot", "expected_instance", "offset", "limit"] {
            let mut bad = args.clone();
            bad.as_object_mut().unwrap().remove(key);
            assert!(Operation::from_parts("chorder_chords_get", bad).is_err());
        }
        for offset in [0, 127] {
            for limit in [1, 16] {
                let mut valid = args.clone();
                valid["offset"] = json!(offset);
                valid["limit"] = json!(limit);
                Operation::from_parts("chorder_chords_get", valid)
                    .unwrap()
                    .validate()
                    .unwrap();
            }
        }
    }

    #[test]
    fn chorder_learning_target_refuses_unbound_or_generic_gui_policies() {
        let target = json!({"track":"Scratch","slot":0,"expected_instance":"12345678-1234-1234-1234-123456789ABC"});
        for operation in ["chorder_learning_get", "chorder_learning_set"] {
            let mut base = target.clone();
            if operation.ends_with("set") {
                base["change"] = json!({"kind":"input_pitch","pitch":null});
            }
            for (key, value) in [
                ("track", json!(" ")),
                ("track", json!("x\0y")),
                ("track", json!("x".repeat(257))),
                ("slot", json!(16)),
                (
                    "expected_instance",
                    json!("00000000-0000-0000-0000-000000000000"),
                ),
                (
                    "expected_instance",
                    json!("12345678-1234-1234-1234-123456789abc"),
                ),
            ] {
                let mut args = base.clone();
                args[key] = value;
                assert!(
                    Operation::from_parts(operation, args)
                        .unwrap()
                        .validate()
                        .is_err()
                );
            }
            for key in [
                "plugin",
                "source",
                "param",
                "path",
                "max_views",
                "kind",
                "channel",
            ] {
                let mut args = base.clone();
                args[key] = json!("unexpected");
                assert!(Operation::from_parts(operation, args).is_err());
            }
        }
    }

    #[test]
    fn chorder_learning_schema_distinguishes_required_null_from_missing_pitch() {
        let schema = serde_json::to_value(schemars::schema_for!(ChorderLearningSet)).unwrap();
        let variants = schema["$defs"]["ChorderLearningChange"]["oneOf"]
            .as_array()
            .unwrap();
        let pitch = variants
            .iter()
            .find(|variant| variant["properties"]["kind"]["const"] == "input_pitch")
            .unwrap();
        assert!(
            pitch["required"]
                .as_array()
                .unwrap()
                .contains(&json!("pitch"))
        );
        let definition = &pitch["properties"]["pitch"];
        assert_eq!(definition["minimum"], 0);
        assert_eq!(definition["maximum"], 127);
        assert_eq!(definition["type"], json!(["integer", "null"]));
    }

    #[test]
    fn fixture_context_is_an_optional_bound_music_inspection() {
        for kind in ["instrument", "note_effect"] {
            let args = json!({"kind":kind,"track":"FSP Verify Keys","slot":0,"plugin":"Expected",
                "source":"dsp","expected_instance":"12345678-1234-1234-1234-123456789ABC","include_context":true});
            let op = Operation::from_parts("plugin_inspect", args).unwrap();
            op.validate().unwrap();
            assert!(op.is_read_only());
            assert_eq!(op.wire().1["include_context"], true);
        }
        for extra in [json!({}), json!({"include_context":false})] {
            let mut args = json!({"channel":"Scratch","slot":0});
            args.as_object_mut()
                .unwrap()
                .extend(extra.as_object().unwrap().clone());
            let op = Operation::from_parts("plugin_inspect", args).unwrap();
            op.validate().unwrap();
            assert_eq!(
                op.wire().1.get("include_context").is_some(),
                extra.get("include_context").is_some()
            );
        }
    }

    #[test]
    fn fixture_context_refuses_other_operations_and_malformed_flags() {
        for value in [
            json!(true),
            json!(false),
            Value::Null,
            json!("true"),
            json!(1),
        ] {
            let args = json!({"channel":"Scratch","slot":0,"include_context":value});
            assert!(
                Operation::from_parts("plugin_parameters", args)
                    .map_or(true, |op| op.validate().is_err())
            );
        }
        for value in [Value::Null, json!("true"), json!(1), json!({})] {
            assert!(
                Operation::from_parts(
                    "plugin_inspect",
                    json!({"channel":"Scratch","slot":0,"include_context":value})
                )
                .is_err()
            );
        }
    }

    #[test]
    fn fixture_context_requires_exact_target_provider_and_no_node_inventory() {
        let base = json!({"kind":"instrument","track":"FSP Verify Keys","plugin":"Expected","source":"dsp",
            "expected_instance":"12345678-1234-1234-1234-123456789ABC","include_context":true});
        for (key, value) in [
            ("kind", json!("effect")),
            ("track", json!(" ")),
            ("plugin", json!("")),
            ("track", json!("x".repeat(513))),
            ("plugin", json!("x\n")),
            ("source", json!("auto")),
            (
                "expected_instance",
                json!("00000000-0000-0000-0000-000000000000"),
            ),
            ("expected_instance", json!("stale")),
            ("include_nodes", json!(true)),
            ("node_scope", json!("target")),
            ("slot", json!(1)),
        ] {
            let mut args = base.clone();
            args[key] = value;
            assert!(
                Operation::from_parts("plugin_inspect", args)
                    .map_or(true, |op| op.validate().is_err()),
                "{key}"
            );
        }
        for key in ["kind", "track", "plugin", "source", "expected_instance"] {
            let mut args = base.clone();
            args.as_object_mut().unwrap().remove(key);
            assert!(
                Operation::from_parts("plugin_inspect", args)
                    .unwrap()
                    .validate()
                    .is_err(),
                "{key}"
            );
        }
        let mut controller = base;
        controller["source"] = json!("controller");
        controller["include_nodes"] = json!(false);
        Operation::from_parts("plugin_inspect", controller)
            .unwrap()
            .validate()
            .unwrap();
    }

    #[test]
    fn impact_output_change_requires_bound_output_and_two_distinct_states() {
        let base = json!({"track":"Scratch Impact","output_index":1,"output_name":"Impact St 2",
            "expected_active":false,"active":true,
            "expected_instance":"12345678-1234-1234-1234-123456789ABC"});
        let operation = Operation::from_parts("impact_output_set", base.clone()).unwrap();
        assert!(operation.validate().is_ok() && !operation.is_read_only());
        assert_eq!(
            operation.wire(),
            ("impactOutputSet".to_string(), base.clone())
        );
        for (field, value) in [
            ("output_index", json!(0)),
            ("output_index", json!(32)),
            ("output_name", json!("")),
            ("track", json!("")),
            ("active", json!(false)),
            ("expected_instance", json!("")),
        ] {
            let mut invalid = base.clone();
            invalid[field] = value;
            assert!(
                Operation::from_parts("impact_output_set", invalid)
                    .unwrap()
                    .validate()
                    .is_err()
            );
        }
        let mut invalid = base;
        invalid["address"] = json!(123);
        assert!(Operation::from_parts("impact_output_set", invalid).is_err());
    }

    #[test]
    fn chorder_clear_accepts_only_an_exact_note_effect_and_model_guard() {
        let base = json!({
            "kind": "note_effect", "track": "Scratch", "slot": 0, "plugin": "Chorder",
            "expected_instance": "12345678-1234-1234-1234-123456789ABC",
            "action": "clear_chorder_selected",
            "chorder_guard": {"expected_input_pitch": 61, "expected_model_sha256": "a".repeat(64)}
        });
        let operation = Operation::from_parts("plugin_action", base.clone()).unwrap();
        operation.validate().unwrap();
        assert!(operation.requires_explicit_document());
        assert!(!operation.is_read_only());
        assert_eq!(operation.wire().1["chorder_guard"], base["chorder_guard"]);
        for (field, value) in [
            ("chorder_guard", Value::Null),
            (
                "chorder_guard",
                json!({"expected_input_pitch": 128, "expected_model_sha256": "a".repeat(64)}),
            ),
            (
                "chorder_guard",
                json!({"expected_input_pitch": 61, "expected_model_sha256": "A".repeat(64)}),
            ),
            ("plugin", json!("Arpeggiator")),
            ("kind", json!("instrument")),
            ("action", json!("retrigger_scope")),
        ] {
            let mut invalid = base.clone();
            invalid[field] = value;
            assert!(
                Operation::from_parts("plugin_action", invalid)
                    .and_then(|operation| operation.validate())
                    .is_err(),
                "{field}"
            );
        }
    }

    #[test]
    fn button_actions_accept_only_a_bound_finite_action() {
        let args = json!({"channel":"Scratch","slot":0,"plugin":"Expander",
            "expected_instance":"12345678-1234-1234-1234-123456789ABC",
            "action":"swap_filter_frequencies"});
        let operation = Operation::from_parts("plugin_action", args.clone()).unwrap();
        operation.validate().unwrap();
        assert!(!operation.is_read_only());
        assert_eq!(operation.wire().0, "pluginAction");
        for (action, plugin) in [
            ("reset_meter_hold", "Level Meter"),
            ("reset_meter_loudness", "Level Meter"),
            ("reset_minimum_reduction", "Limiter"),
            ("retrigger_scope", "Scope"),
        ] {
            let mut meter = args.clone();
            meter["action"] = json!(action);
            meter["plugin"] = json!(plugin);
            let operation = Operation::from_parts("plugin_action", meter).unwrap();
            operation.validate().unwrap();
            assert_eq!(operation.wire().1["action"], action);
        }
        for field in ["source", "param", "value", "method", "path", "token"] {
            let mut invalid = args.clone();
            invalid[field] = json!("unchecked");
            assert!(Operation::from_parts("plugin_action", invalid).is_err());
        }
        let mut invalid = args.clone();
        invalid["action"] = json!("reset_anything");
        assert!(Operation::from_parts("plugin_action", invalid).is_err());
        for (field, value) in [("plugin", ""), ("expected_instance", "")] {
            let mut invalid = args.clone();
            invalid[field] = json!(value);
            assert!(
                Operation::from_parts("plugin_action", invalid)
                    .unwrap()
                    .validate()
                    .is_err()
            );
        }
    }

    #[test]
    fn minimum_reduction_action_has_no_unchecked_parameter_or_binding_escape() {
        let base = json!({"channel":"Scratch","slot":0,"plugin":"Limiter",
            "expected_instance":"12345678-1234-1234-1234-123456789ABC",
            "action":"reset_minimum_reduction"});
        let operation = Operation::from_parts("plugin_action", base.clone()).unwrap();
        operation.validate().unwrap();
        assert_eq!(operation.wire().1, base);
        for key in [
            "param",
            "class_uid",
            "value",
            "source",
            "method",
            "path",
            "token",
        ] {
            let mut invalid = base.clone();
            invalid[key] = json!("unchecked");
            assert!(
                Operation::from_parts("plugin_action", invalid).is_err(),
                "{key}"
            );
        }
        for key in ["plugin", "expected_instance", "action"] {
            let mut invalid = base.clone();
            invalid.as_object_mut().unwrap().remove(key);
            assert!(
                Operation::from_parts("plugin_action", invalid).is_err(),
                "{key}"
            );
        }
    }

    #[test]
    fn model_catalogs_are_read_only_finite_and_bound_to_the_standard_target() {
        let base = json!({"channel":"Scratch","slot":0,"plugin":"Mustang Native",
            "expected_instance":"12345678-1234-1234-1234-123456789ABC","catalog":"effects"});
        for catalog in ["categories", "effects"] {
            let mut args = base.clone();
            args["catalog"] = json!(catalog);
            let operation = Operation::from_parts("plugin_models", args).unwrap();
            operation.validate().unwrap();
            assert!(operation.is_read_only());
            assert_eq!(operation.wire().0, "pluginModels");
            assert_eq!(operation.wire().1["catalog"], catalog);
            assert!(operation.wire().1.get("source").is_none());
        }
        for field in [
            "source",
            "token",
            "path",
            "model_name",
            "method",
            "classID",
            "native_address",
            "selection",
        ] {
            let mut bad = base.clone();
            bad[field] = json!("unchecked");
            assert!(Operation::from_parts("plugin_models", bad).is_err());
        }
        for key in ["catalog", "plugin", "expected_instance"] {
            let mut bad = base.clone();
            bad.as_object_mut().unwrap().remove(key);
            assert!(Operation::from_parts("plugin_models", bad).is_err());
        }
        for (key, value) in [
            ("catalog", json!("cabinet")),
            ("plugin", json!(" ")),
            ("expected_instance", json!("")),
            (
                "expected_instance",
                json!("00000000-0000-0000-0000-000000000000"),
            ),
            (
                "expected_instance",
                json!("12345678-1234-1234-1234-123456789abc"),
            ),
            ("offset", json!(4097)),
            ("limit", json!(0)),
            ("limit", json!(33)),
            ("slot", json!(16)),
        ] {
            let mut bad = base.clone();
            bad[key] = value;
            assert!(
                Operation::from_parts("plugin_models", bad)
                    .map_or(true, |op| op.validate().is_err())
            );
        }
        let mut bounded = base.clone();
        bounded["offset"] = json!(4096);
        bounded["limit"] = json!(32);
        Operation::from_parts("plugin_models", bounded)
            .unwrap()
            .validate()
            .unwrap();
        for key in ["channel", "slot"] {
            let mut bad = base.clone();
            bad.as_object_mut().unwrap().remove(key);
            assert!(
                Operation::from_parts("plugin_models", bad)
                    .unwrap()
                    .validate()
                    .is_err()
            );
        }
        for target in [
            json!({"kind":"instrument","track":"Scratch"}),
            json!({"kind":"note_effect","track":"Scratch","slot":15}),
            json!({"kind":"mix_fx","channel":"Scratch"}),
            json!({"kind":"panner","channel":"Scratch","slot":0}),
        ] {
            let mut args = base.clone();
            args.as_object_mut().unwrap().remove("channel");
            args.as_object_mut().unwrap().remove("slot");
            args.as_object_mut()
                .unwrap()
                .extend(target.as_object().unwrap().clone());
            Operation::from_parts("plugin_models", args)
                .unwrap()
                .validate()
                .unwrap();
        }
    }

    #[test]
    fn native_details_require_a_bound_target_and_explicit_provider() {
        let args = json!({"channel":"Scratch","slot":0,"plugin":"Expected","param":"model","source":"dsp",
            "expected_instance":"12345678-1234-1234-1234-123456789ABC"});
        let operation = Operation::from_parts("plugin_parameter_details", args.clone()).unwrap();
        assert!(operation.is_read_only());
        assert_eq!(operation.wire().0, "pluginParameterDetails");
        operation.validate().unwrap();
        for flag in [false, true] {
            let mut with_owner = args.clone();
            with_owner["include_owner"] = json!(flag);
            let operation = Operation::from_parts("plugin_parameter_details", with_owner).unwrap();
            operation.validate().unwrap();
            assert_eq!(operation.wire().1["include_owner"], flag);
        }
        let mut malformed_owner = args.clone();
        malformed_owner["include_owner"] = json!("true");
        assert!(Operation::from_parts("plugin_parameter_details", malformed_owner).is_err());
        for (key, value) in [
            ("source", json!("auto")),
            ("param", json!("")),
            ("expected_instance", json!("")),
        ] {
            let mut invalid = args.clone();
            invalid[key] = value;
            assert!(
                Operation::from_parts("plugin_parameter_details", invalid)
                    .unwrap()
                    .validate()
                    .is_err()
            );
        }
        let mut invalid = args;
        invalid["method"] = json!("invoke");
        assert!(Operation::from_parts("plugin_parameter_details", invalid).is_err());
    }

    #[test]
    fn gui_parameter_comparison_is_a_strict_finite_read_opt_in() {
        let base = json!({"kind":"note_effect","track":"Scratch","slot":0,"plugin":"Chorder",
            "param":"chorder.autofill","source":"dsp","expected_instance":"12345678-1234-1234-1234-123456789ABC"});
        let legacy = Operation::from_parts("plugin_parameter_details", base.clone()).unwrap();
        let mut disabled = base.clone();
        disabled["compare_gui"] = json!(false);
        let disabled = Operation::from_parts("plugin_parameter_details", disabled).unwrap();
        disabled.validate().unwrap();
        assert_eq!(legacy.wire().1, disabled.wire().1);
        assert!(legacy.wire().1.get("compare_gui").is_none());
        let mut enabled = base.clone();
        enabled["compare_gui"] = json!(true);
        for include_owner in [false, true] {
            let mut input = enabled.clone();
            input["include_owner"] = json!(include_owner);
            let operation = Operation::from_parts("plugin_parameter_details", input).unwrap();
            operation.validate().unwrap();
            assert!(operation.is_read_only());
            assert_eq!(operation.wire().1["compare_gui"], true);
            assert_eq!(operation.wire().1["include_owner"], include_owner);
        }
        for selector in [Value::Null, json!("true"), json!(1), json!({}), json!([])] {
            let mut invalid = base.clone();
            invalid["compare_gui"] = selector;
            assert!(Operation::from_parts("plugin_parameter_details", invalid).is_err());
        }
        for (field, value) in [
            ("plugin", json!("Other")),
            ("param", json!("autofill")),
            ("source", json!("controller")),
            ("expected_instance", json!("")),
            (
                "expected_instance",
                json!("00000000-0000-0000-0000-000000000000"),
            ),
            (
                "expected_instance",
                json!("12345678-1234-1234-1234-123456789abc"),
            ),
        ] {
            let mut invalid = enabled.clone();
            invalid[field] = value;
            assert!(
                Operation::from_parts("plugin_parameter_details", invalid)
                    .unwrap()
                    .validate()
                    .is_err()
            );
        }
        let schema = serde_json::to_value(schemars::schema_for!(PluginParameterDetails)).unwrap();
        assert_eq!(schema["properties"]["compare_gui"]["type"], "boolean");
    }

    #[test]
    fn parameter_formatting_accepts_only_explicit_bounded_numeric_queries() {
        let base = json!({"channel":"Scratch","slot":0,"plugin":"Expected","param":"model","source":"dsp",
            "expected_instance":"12345678-1234-1234-1234-123456789ABC","values":[0.0,1.0,0.0]});
        for source in ["dsp", "controller"] {
            for values in [
                vec![0.0],
                vec![1.0; 32],
                vec![-9_007_199_254_740_991.0, 9_007_199_254_740_991.0],
            ] {
                let mut args = base.clone();
                args["source"] = json!(source);
                args["values"] = json!(values);
                let operation = Operation::from_parts("plugin_parameter_format", args).unwrap();
                operation.validate().unwrap();
                assert!(operation.is_read_only());
                let (name, wire) = operation.wire();
                assert_eq!(name, "pluginParameterFormat");
                assert_eq!(wire["values"], json!(values));
            }
        }
        for (field, value) in [
            ("source", json!("auto")),
            ("expected_instance", json!("")),
            ("plugin", json!(" ")),
            ("param", json!("")),
            ("param", json!("x".repeat(513))),
            ("param", json!("x\0y")),
            ("values", json!([])),
            ("values", json!(vec![0.0; 33])),
            ("values", json!([9_007_199_254_740_992.0])),
            ("values", json!([-9_007_199_254_740_992.0])),
        ] {
            let mut args = base.clone();
            args[field] = value;
            assert!(
                Operation::from_parts("plugin_parameter_format", args)
                    .unwrap()
                    .validate()
                    .is_err()
            );
        }
        for (field, value) in [
            ("source", json!("arbitrary")),
            ("path", json!("plugin.file")),
            ("method", json!("setValue")),
            ("values", json!(["0"])),
            ("values", json!([null])),
            ("values", json!(0)),
        ] {
            let mut args = base.clone();
            args[field] = value;
            assert!(Operation::from_parts("plugin_parameter_format", args).is_err());
        }
        for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let mut operation =
                Operation::from_parts("plugin_parameter_format", base.clone()).unwrap();
            let Operation::PluginParameterFormat(query) = &mut operation else {
                unreachable!()
            };
            query.values = vec![value];
            assert!(operation.validate().is_err());
        }
    }

    #[test]
    fn parameter_digests_require_a_bound_target_and_an_explicit_indexed_source() {
        let base = json!({"channel":"Scratch","slot":0,"plugin":"Expected","source":"dsp",
            "expected_instance":"12345678-1234-1234-1234-123456789ABC"});
        for source in ["dsp", "controller"] {
            let mut args = base.clone();
            args["source"] = json!(source);
            let operation = Operation::from_parts("plugin_parameter_digest", args).unwrap();
            operation.validate().unwrap();
            assert!(operation.is_read_only());
            let (name, wire) = operation.wire();
            assert_eq!(name, "pluginParameterDigest");
            assert_eq!(wire["source"], source);
        }
        for (field, value) in [
            ("plugin", json!(" ")),
            ("expected_instance", json!("")),
            ("expected_instance", json!("not-an-instance")),
            ("channel", json!("")),
            ("slot", json!(16)),
        ] {
            let mut args = base.clone();
            args[field] = value;
            assert!(
                Operation::from_parts("plugin_parameter_digest", args)
                    .unwrap()
                    .validate()
                    .is_err()
            );
        }
        for (field, value) in [
            ("source", json!("auto")),
            ("source", json!("arbitrary")),
            ("slot", json!(0.5)),
            ("param", json!("gain")),
            ("values", json!([0])),
            ("offset", json!(0)),
            ("limit", json!(1)),
            ("options", json!({})),
            ("hash", json!("client-hash")),
            ("hash_algorithm", json!("other")),
            ("path", json!("plugin.file")),
            ("method", json!("invoke")),
        ] {
            let mut args = base.clone();
            args[field] = value;
            assert!(Operation::from_parts("plugin_parameter_digest", args).is_err());
        }
        for field in ["plugin", "source", "expected_instance"] {
            let mut args = base.clone();
            args.as_object_mut().unwrap().remove(field);
            assert!(Operation::from_parts("plugin_parameter_digest", args).is_err());
        }
        for (kind, target, slot, valid) in [
            ("effect", "channel", Some(15), true),
            ("effect", "channel", None, false),
            ("instrument", "track", None, true),
            ("instrument", "track", Some(1), false),
            ("note_effect", "track", Some(15), true),
            ("note_effect", "track", Some(16), false),
            ("panner", "channel", None, true),
            ("panner", "channel", Some(1), false),
            ("mix_fx", "channel", None, true),
            ("mix_fx", "channel", Some(1), false),
        ] {
            let mut args = json!({"plugin":"Expected","source":"dsp","expected_instance":base["expected_instance"],"kind":kind,"slot":slot});
            args[target] = json!("Scratch");
            assert_eq!(
                Operation::from_parts("plugin_parameter_digest", args)
                    .unwrap()
                    .validate()
                    .is_ok(),
                valid
            );
        }
    }

    #[test]
    fn unknown_operations_and_fields_are_rejected() {
        assert!(Operation::from_parts("eval", json!({"code":"arbitrary"})).is_err());
        assert!(
            Operation::from_parts(
                "trackTask",
                json!({"ops":[{"op":"eval","code":"arbitrary"}]})
            )
            .is_err()
        );
        assert!(
            Operation::from_parts(
                "setChannel",
                json!({"channel":"a","field":"mute","value":true,"unexpected":42})
            )
            .is_err()
        );
    }

    #[test]
    fn named_audio_track_creation_uses_the_guarded_track_task_contract() {
        let operation = Operation::from_parts(
            "trackTask",
            json!({"ops":[{"op":"addAudioTrack","name":"Surround scratch","format":"5.1"}]}),
        )
        .unwrap();
        assert!(operation.validate().is_ok());
        assert!(!operation.is_read_only());
        assert_eq!(operation.wire().0, "trackTask");
        assert_eq!(
            operation.wire().1,
            json!({"ops":[{"op":"addAudioTrack","name":"Surround scratch","format":"5.1"}]})
        );
        for args in [
            json!({"ops":[{"op":"addAudioTrack","name":"Scratch"}]}),
            json!({"ops":[{"op":"addAudioTrack","format":"5.1"}]}),
            json!({"ops":[{"op":"addAudioTrack","name":"Scratch","format":"5.1","script":"unchecked"}]}),
        ] {
            assert!(Operation::from_parts("trackTask", args).is_err());
        }
    }

    #[test]
    fn slot_removal_and_positioned_moves_take_exact_bounded_fields() {
        let valid = [
            json!({"op":"removeInsert","channel":"Kik In 2","slot":0,"plugin":"Pro EQ"}),
            json!({"op":"removeSend","channel":"Kik In","index":1,"to":"SC - Bass DI 2 · Inserts · Compressor"}),
            json!({"op":"moveToFolder","track":"Drums","folder":"New Mix","index":0}),
        ];
        for op in &valid {
            let operation = Operation::from_parts("trackTask", json!({"ops":[op]})).unwrap();
            operation.validate().unwrap();
            assert!(!operation.is_read_only());
            assert_eq!(operation.wire(), ("trackTask".into(), json!({"ops":[op]})));
        }
        for (op, field, value) in [
            (0, "slot", json!(16)),
            (1, "index", json!(8)),
            (2, "index", json!(4096)),
            (0, "plugin", json!(" ")),
            (1, "to", json!("x\0y")),
            (2, "folder", json!("x".repeat(257))),
        ] {
            let mut edit = valid[op].clone();
            edit[field] = value;
            let operation = Operation::from_parts("trackTask", json!({"ops":[edit]})).unwrap();
            assert!(operation.validate().is_err(), "{field}");
        }
        for (op, field, value) in [
            (0, "slot", json!(-1)),
            (1, "index", json!(1.5)),
            (2, "index", json!("0")),
            (0, "expected", json!("Pro EQ")),
        ] {
            let mut edit = valid[op].clone();
            edit[field] = value;
            assert!(
                Operation::from_parts("trackTask", json!({"ops":[edit]})).is_err(),
                "{field}"
            );
        }
        for (op, field) in [(0, "plugin"), (1, "to"), (2, "index")] {
            let mut edit = valid[op].clone();
            edit.as_object_mut().unwrap().remove(field);
            assert!(
                Operation::from_parts("trackTask", json!({"ops":[edit]})).is_err(),
                "{field}"
            );
        }
    }

    #[test]
    fn audio_track_name_and_format_are_bounded_before_dispatch() {
        for field in ["name", "format"] {
            for invalid_value in ["".into(), " \t ".into(), "x\0y".into(), "x".repeat(257)] {
                let mut op = json!({"op":"addAudioTrack","name":"Scratch","format":"5.1"});
                op[field] = json!(invalid_value);
                let operation = Operation::from_parts("trackTask", json!({"ops":[op]})).unwrap();
                assert!(operation.validate().is_err(), "field: {field}");
            }
            let mut op = json!({"op":"addAudioTrack","name":"Scratch","format":"5.1"});
            op[field] = json!("x".repeat(256));
            let operation = Operation::from_parts("trackTask", json!({"ops":[op]})).unwrap();
            assert!(operation.validate().is_ok());
        }
    }

    #[test]
    fn track_edits_preserve_an_optional_exact_plugin_class_id_on_wire() {
        for entry in [
            json!({"op":"addPlugin","channel":"Scratch","plugin":"Shared name"}),
            json!({"op":"addInstrumentTrack","instrument":"Shared name","name":"New track"}),
        ] {
            let mut selected = entry.clone();
            selected["classId"] = json!("{F8A2BFA1-2C5B-482C-AEA3-3925E25D8A29}");
            let internal_tag = format!("{}ByClass", entry["op"].as_str().unwrap());
            let args = json!({"ops":[entry, selected, {"op":"events","track":"Scratch"}]});
            let operation = Operation::from_parts("trackTask", args.clone()).unwrap();
            operation.validate().unwrap();
            assert!(!operation.is_read_only());

            let mut wire_args = args;
            wire_args["ops"][1]["op"] = json!(internal_tag);
            assert!(
                Operation::from_parts("trackTask", json!({"ops":[wire_args["ops"][1]]})).is_err()
            );
            assert_eq!(operation.wire(), ("trackTask".into(), wire_args));
        }

        let schema = serde_json::to_value(schemars::schema_for!(TrackEdit)).unwrap();
        for op in ["addPlugin", "addInstrumentTrack"] {
            let variant = schema["oneOf"]
                .as_array()
                .unwrap()
                .iter()
                .find(|variant| variant["properties"]["op"]["const"] == op)
                .unwrap();
            assert_eq!(
                variant["properties"]["classId"],
                json!({"type":"string","minLength":1,"maxLength":256})
            );
            assert!(
                !variant["required"]
                    .as_array()
                    .unwrap()
                    .contains(&json!("classId"))
            );
        }
    }

    #[test]
    fn invalid_plugin_class_ids_do_not_fall_back_to_name_only_edits() {
        for mut op in [
            json!({"op":"addPlugin","channel":"Scratch","plugin":"Shared name"}),
            json!({"op":"addInstrumentTrack","instrument":"Shared name"}),
        ] {
            for id in [
                Value::Null,
                json!(17),
                json!(""),
                json!("leading "),
                json!("id\u{0085}"),
                json!("id\u{009f}"),
                json!("id\u{3000}"),
                json!("x".repeat(257)),
                json!("é".repeat(129)),
            ] {
                op["classId"] = id;
                assert!(
                    Operation::from_parts("trackTask", json!({"ops":[op]}))
                        .and_then(|operation| operation.validate())
                        .is_err(),
                    "{op}"
                );
            }
            op["classId"] = json!("é".repeat(128));
            Operation::from_parts("trackTask", json!({"ops":[op]}))
                .unwrap()
                .validate()
                .unwrap();
        }
    }

    #[test]
    fn plugin_write_needs_one_value_and_normalized_range() {
        let op = Operation::from_parts(
            "setPluginParam",
            json!({"channel":"a","slot":0,"plugin":"Limiter","param":"gain","normalized":2.0}),
        )
        .unwrap();
        assert!(op.validate().is_err());
        let op = Operation::from_parts(
            "setPluginParam",
            json!({"channel":"a","slot":0,"plugin":"Limiter","param":"gain","normalized":0.5,"value":1.0}),
        )
        .unwrap();
        assert!(op.validate().is_err());
    }

    #[test]
    fn plugin_writes_accept_only_finite_native_source_names() {
        for source in ["auto", "dsp", "controller"] {
            let operation = Operation::from_parts(
                "setPluginParam",
                json!({"channel":"Scratch","slot":0,"plugin":"Pro EQ","param":"highcut.hcfreq","value":5000,"source":source}),
            )
            .unwrap();
            assert!(operation.validate().is_ok());
            assert_eq!(operation.wire().1["source"], source);
            assert!(!operation.is_read_only());
        }
        assert!(Operation::from_parts("setPluginParam", json!({"channel":"Scratch","slot":0,"plugin":"Pro EQ","param":"gain","value":0,"source":"arbitrary"})).is_err());
    }

    #[test]
    fn rumble_serialization_is_one_closed_read_only_state_action() {
        let base = json!({"channel":"Scratch","slot":0,"plugin":"Rumble Native","expected_instance":"12345678-1234-1234-1234-123456789ABC","action":"inspect_rumble_serialization"});
        let operation = Operation::from_parts("plugin_state", base.clone()).unwrap();
        assert!(operation.validate().is_ok());
        assert!(operation.is_read_only());
        assert!(operation.requires_explicit_document());
        for (key, value) in [
            ("token", json!("issued")),
            ("plugin", json!("Other")),
            ("expected_instance", json!("")),
        ] {
            let mut bad = base.clone();
            bad[key] = value;
            assert!(
                Operation::from_parts("plugin_state", bad)
                    .unwrap()
                    .validate()
                    .is_err()
            );
        }
    }

    #[test]
    fn rumble_processor_state_is_a_closed_explicit_context_read() {
        let base = json!({"channel":"Scratch","slot":0,"plugin":"Rumble Native","expected_instance":"12345678-1234-1234-1234-123456789ABC","action":"read_rumble_state"});
        let op = Operation::from_parts("plugin_state", base.clone()).unwrap();
        assert!(op.validate().is_ok());
        assert!(op.is_read_only());
        assert!(op.requires_explicit_document());
        for (key, value) in [
            ("token", json!("private")),
            ("plugin", json!("Other")),
            ("expected_instance", json!("")),
        ] {
            let mut bad = base.clone();
            bad[key] = value;
            assert!(
                Operation::from_parts("plugin_state", bad)
                    .unwrap()
                    .validate()
                    .is_err()
            );
        }
        for key in ["source", "path", "bytes", "rumble_slot"] {
            let mut bad = base.clone();
            bad[key] = json!("private");
            assert!(Operation::from_parts("plugin_state", bad).is_err());
        }
    }

    #[test]
    fn mustang_processor_state_requires_an_exact_effect_and_document() {
        let base = json!({"channel":"Scratch","slot":0,"plugin":"Mustang Native","expected_instance":"12345678-1234-1234-1234-123456789ABC","action":"read_mustang_state"});
        let op = Operation::from_parts("plugin_state", base.clone()).unwrap();
        assert!(op.validate().is_ok());
        assert!(op.is_read_only());
        assert!(op.requires_explicit_document());
        for (key, value) in [
            ("token", json!("private")),
            ("plugin", json!("Rumble Native")),
            (
                "expected_instance",
                json!("00000000-0000-0000-0000-000000000000"),
            ),
            (
                "expected_instance",
                json!("12345678-1234-1234-1234-123456789abc"),
            ),
            ("kind", json!("instrument")),
        ] {
            let mut bad = base.clone();
            bad[key] = value;
            assert!(
                Operation::from_parts("plugin_state", bad)
                    .unwrap()
                    .validate()
                    .is_err()
            );
        }
    }

    #[test]
    fn plugin_state_requires_a_bound_instance_and_finite_token_actions() {
        let base = json!({"channel":"Scratch","slot":0,"plugin":"Pro EQ","expected_instance":"12345678-1234-1234-1234-123456789ABC","action":"capture"});
        let capture = Operation::from_parts("plugin_state", base.clone()).unwrap();
        assert!(capture.validate().is_ok());
        assert!(!capture.is_read_only());
        assert_eq!(capture.wire().0, "pluginState");
        for action in ["restore", "release"] {
            let mut args = base.clone();
            args["action"] = json!(action);
            assert!(
                Operation::from_parts("plugin_state", args.clone())
                    .unwrap()
                    .validate()
                    .is_err()
            );
            args["token"] = json!("issued-token-123");
            assert!(
                Operation::from_parts("plugin_state", args)
                    .unwrap()
                    .validate()
                    .is_ok()
            );
        }
        for (field, value) in [
            ("token", json!("imported")),
            ("expected_instance", json!("")),
        ] {
            let mut args = base.clone();
            args[field] = value;
            assert!(
                Operation::from_parts("plugin_state", args)
                    .unwrap()
                    .validate()
                    .is_err()
            );
        }
        for field in ["bytes", "path", "source", "method"] {
            let mut args = base.clone();
            args[field] = json!("untrusted");
            assert!(Operation::from_parts("plugin_state", args).is_err());
        }
    }

    #[test]
    fn insert_chain_state_has_its_own_finite_folder_lifecycle_contract() {
        let token = "ABCDEF0123456789".repeat(4);
        let folder = "12345678-1234-1234-1234-123456789ABC";
        for action in ["capture", "restore", "release"] {
            let mut args = json!({"channel":"Scratch","action":action,"expected_folder":folder});
            if action != "capture" {
                args["token"] = json!(token);
            }
            let operation = Operation::from_parts("insert_chain_state", args.clone()).unwrap();
            assert!(operation.validate().is_ok());
            assert!(!operation.is_read_only());
            assert_eq!(operation.wire(), ("insertChainState".into(), args));
        }
        for extra in [
            json!({"channel":""}),
            json!({"channel":"x".repeat(257)}),
            json!({"channel":"🎸".repeat(129)}),
            json!({"channel":"bad\nchannel"}),
            json!({"expected_folder":"00000000-0000-0000-0000-000000000000"}),
            json!({"expected_folder":folder.to_lowercase()}),
            json!({"expected_folder":"foreign"}),
            json!({"token":token}),
            json!({"token":null}),
            json!({"expected_folder":null}),
            json!({"action":"restore"}),
            json!({"action":"release","token":"a".repeat(64)}),
            json!({"action":"release","token":"A".repeat(63)}),
            json!({"action":"load"}),
        ] {
            let mut args = json!({"channel":"Scratch","action":"capture"});
            args.as_object_mut()
                .unwrap()
                .extend(extra.as_object().unwrap().clone());
            assert!(
                Operation::from_parts("insert_chain_state", args)
                    .and_then(|operation| operation.validate())
                    .is_err()
            );
        }
        for field in [
            "slot",
            "plugin",
            "kind",
            "expected_instance",
            "path",
            "url",
            "bytes",
            "xml",
            "script",
            "bridge_session",
            "document_epoch",
        ] {
            let mut args = json!({"channel":"Scratch","action":"capture"});
            args[field] = json!("untrusted");
            assert!(Operation::from_parts("insert_chain_state", args).is_err());
        }
    }

    #[test]
    fn cv_preset_settings_apply_is_a_document_bound_exact_mutation() {
        let args = json!({"kind":"instrument","track":"Scratch","plugin":"CV Instrument",
            "expected_instance":"12345678-1234-1234-1234-123456789ABC",
            "action":"apply_cv_preset_settings","catalog_token":"A".repeat(64),"index":7});
        let op = Operation::from_parts("plugin_presets", args.clone()).unwrap();
        op.validate().unwrap();
        assert!(!op.is_read_only());
        assert!(op.requires_explicit_document());
        assert_eq!(op.wire(), ("pluginPresets".into(), args.clone()));
        for (key, value) in [
            ("plugin", json!("Other")),
            ("kind", json!("effect")),
            ("track", json!(" ")),
            ("channel", json!("Scratch")),
            ("slot", json!(1)),
            ("offset", json!(0)),
            ("index", json!(4096)),
            ("catalog_token", Value::Null),
            ("path", json!("/unsupported.preset")),
            ("bytes", json!("unsupported")),
            (
                "expected_instance",
                json!("00000000-0000-0000-0000-000000000000"),
            ),
        ] {
            let mut invalid = args.clone();
            invalid[key] = value;
            assert!(
                Operation::from_parts("plugin_presets", invalid)
                    .and_then(|op| op.validate())
                    .is_err(),
                "{key}"
            );
        }
    }

    #[test]
    fn cv_preset_settings_requires_the_exact_bound_catalog_action() {
        let args = json!({"kind":"instrument","track":"Scratch","plugin":"CV Instrument",
            "expected_instance":"12345678-1234-1234-1234-123456789ABC",
            "action":"inspect_cv_preset_settings","catalog_token":"A".repeat(64),"index":7});
        let op = Operation::from_parts("plugin_presets", args.clone()).unwrap();
        op.validate().unwrap();
        assert!(op.is_read_only());
        assert!(op.requires_explicit_document());
        assert_eq!(op.wire(), ("pluginPresets".into(), args.clone()));
        for (key, value) in [
            ("plugin", json!("Other")),
            ("kind", json!("insert")),
            ("track", json!(" ")),
            ("channel", json!("Scratch")),
            ("slot", json!(1)),
            ("offset", json!(0)),
            ("limit", json!(1)),
            ("index", json!(4096)),
            ("index", Value::Null),
            ("catalog_token", Value::Null),
            ("catalog_token", json!("a".repeat(64))),
            ("path", json!("/unsupported.preset")),
            ("bytes", json!("unsupported")),
            (
                "expected_instance",
                json!("00000000-0000-0000-0000-000000000000"),
            ),
        ] {
            let mut invalid = args.clone();
            invalid[key] = value;
            assert!(
                Operation::from_parts("plugin_presets", invalid)
                    .and_then(|op| op.validate())
                    .is_err(),
                "{key}"
            );
        }
    }

    #[test]
    fn preset_actions_accept_only_bound_catalog_pages_or_issued_indices() {
        let base = json!({"channel":"Scratch","slot":0,"plugin":"Pro EQ","expected_instance":"12345678-1234-1234-1234-123456789ABC","action":"list"});
        let token = "ABCDEF0123456789".repeat(4);
        for extra in [
            json!({}),
            json!({"offset":4096,"limit":64}),
            json!({"catalog_token":token,"offset":0,"limit":1}),
            json!({"action":"apply","catalog_token":token,"index":4095}),
            json!({"action":"release","catalog_token":token}),
        ] {
            let mut args = base.clone();
            args.as_object_mut()
                .unwrap()
                .extend(extra.as_object().unwrap().clone());
            let operation = Operation::from_parts("plugin_presets", args).unwrap();
            assert!(operation.validate().is_ok());
            assert!(!operation.is_read_only());
            assert_eq!(operation.wire().0, "pluginPresets");
        }
        for extra in [
            json!({"index":0}),
            json!({"offset":4097}),
            json!({"limit":0}),
            json!({"limit":65}),
            json!({"catalog_token":"imported"}),
            json!({"catalog_token":token.to_lowercase()}),
            json!({"expected_instance":""}),
            json!({"plugin":" "}),
            json!({"action":"apply","index":0}),
            json!({"action":"apply","catalog_token":token}),
            json!({"action":"apply","catalog_token":token,"index":4096}),
            json!({"action":"apply","catalog_token":token,"index":0,"offset":0}),
            json!({"action":"release"}),
            json!({"action":"release","catalog_token":token,"index":0}),
            json!({"action":"release","catalog_token":token,"limit":1}),
        ] {
            let mut args = base.clone();
            args.as_object_mut()
                .unwrap()
                .extend(extra.as_object().unwrap().clone());
            assert!(
                Operation::from_parts("plugin_presets", args)
                    .unwrap()
                    .validate()
                    .is_err()
            );
        }
        for (field, value) in [
            ("action", json!("invoke")),
            ("path", json!("preset.file")),
            ("url", json!("file:///preset")),
            ("bytes", json!([0, 1])),
            ("method", json!("arbitrary")),
            ("limit", json!(-1)),
            ("index", json!(0.5)),
        ] {
            let mut args = base.clone();
            args[field] = value;
            assert!(Operation::from_parts("plugin_presets", args).is_err());
        }
    }

    #[test]
    fn numeric_edit_opt_in_requires_raw_dsp_and_instance_without_changing_legacy_wire() {
        let base = json!({"kind":"note_effect","track":"Scratch","slot":0,"plugin":"Chorder",
            "param":"chorder.autofill","source":"dsp","value":1.0,
            "expected_instance":"12345678-1234-1234-1234-123456789ABC"});
        let legacy = Operation::from_parts("plugin_parameter_set", base.clone()).unwrap();
        assert!(legacy.validate().is_ok());
        assert_eq!(legacy.wire().1, base);
        let serialized = serde_json::to_value(&legacy).unwrap();
        assert!(serialized["args"].get("edit_lifecycle").is_none());
        let mut edited = base.clone();
        edited["edit_lifecycle"] = json!("native_user");
        let operation = Operation::from_parts("plugin_parameter_set", edited.clone()).unwrap();
        assert!(operation.validate().is_ok());
        assert_eq!(operation.wire().1, edited);
        for extra in [
            json!({"source":"controller"}),
            json!({"source":"auto"}),
            json!({"source":null}),
            json!({"expected_instance":null}),
            json!({"value":null}),
            json!({"value":0.5}),
            json!({"value":2}),
            json!({"normalized":1}),
            json!({"text":"On"}),
            json!({"float_bits":"3FF0000000000000"}),
            json!({"param":""}),
        ] {
            let mut invalid = edited.clone();
            invalid
                .as_object_mut()
                .unwrap()
                .extend(extra.as_object().unwrap().clone());
            assert!(
                Operation::from_parts("plugin_parameter_set", invalid)
                    .unwrap()
                    .validate()
                    .is_err()
            );
        }
        for selector in [json!(null), json!(false), json!("unknown"), json!({})] {
            let mut invalid = edited.clone();
            invalid["edit_lifecycle"] = selector;
            assert!(Operation::from_parts("plugin_parameter_set", invalid).is_err());
        }
    }

    #[test]
    fn exact_float_writes_reject_nonfinite_bits_and_implicit_sources() {
        let base = json!({"channel":"Scratch","slot":0,"plugin":"Pro EQ","param":"gain","source":"dsp","float_bits":"8000000000000000"});
        assert!(
            Operation::from_parts("setPluginParam", base.clone())
                .unwrap()
                .validate()
                .is_ok()
        );
        for bits in [
            "",
            "0000",
            "7FF0000000000000",
            "FFF0000000000000",
            "7FF8000000000000",
            "XXXXXXXXXXXXXXXX",
        ] {
            let mut args = base.clone();
            args["float_bits"] = json!(bits);
            assert!(
                Operation::from_parts("setPluginParam", args)
                    .unwrap()
                    .validate()
                    .is_err()
            );
        }
        let mut implicit = base.clone();
        implicit.as_object_mut().unwrap().remove("source");
        assert!(
            Operation::from_parts("setPluginParam", implicit)
                .unwrap()
                .validate()
                .is_err()
        );
        let mut duplicate = base;
        duplicate["value"] = json!(0);
        assert!(
            Operation::from_parts("setPluginParam", duplicate)
                .unwrap()
                .validate()
                .is_err()
        );
    }

    #[test]
    fn bounded_nodes_option_is_only_an_inspection_request() {
        let args = json!({"channel":"Scratch","slot":0,"include_nodes":true});
        let inspect = Operation::from_parts("plugin_inspect", args.clone()).unwrap();
        assert!(inspect.is_read_only());
        assert!(inspect.validate().is_ok());
        assert_eq!(inspect.wire().1["include_nodes"], true);
        assert!(
            Operation::from_parts("plugin_parameters", args)
                .unwrap()
                .validate()
                .is_err()
        );
    }

    #[test]
    fn plugin_controller_inventory_requires_a_bound_inspection_target() {
        let args = json!({"channel":"Scratch","slot":0,"plugin":"Mustang Native",
            "include_nodes":true,"node_scope":"plugin_controller",
            "expected_instance":"12345678-1234-1234-1234-123456789ABC"});
        let operation = Operation::from_parts("plugin_inspect", args.clone()).unwrap();
        assert!(operation.is_read_only());
        operation.validate().unwrap();
        assert_eq!(operation.wire().1["node_scope"], "plugin_controller");
        for field in ["plugin", "expected_instance", "include_nodes"] {
            let mut invalid = args.clone();
            invalid.as_object_mut().unwrap().remove(field);
            assert!(
                Operation::from_parts("plugin_inspect", invalid)
                    .unwrap()
                    .validate()
                    .is_err()
            );
        }
        let mut invalid = args;
        invalid["node_scope"] = json!("unchecked/path");
        assert!(Operation::from_parts("plugin_inspect", invalid).is_err());
    }

    #[test]
    fn cv_ports_is_a_document_bound_exact_cv_dsp_inspection() {
        let args = json!({"kind":"instrument","track":"Scratch CV","plugin":"CV Instrument",
            "source":"dsp","expected_instance":"12345678-1234-1234-1234-123456789ABC",
            "include_nodes":true,"node_scope":"cv_ports"});
        let operation = Operation::from_parts("plugin_inspect", args.clone()).unwrap();
        operation.validate().unwrap();
        assert!(operation.is_read_only());
        assert!(operation.requires_explicit_document());
        assert_eq!(operation.wire().1["node_scope"], "cv_ports");
        for field in [
            "kind",
            "track",
            "plugin",
            "source",
            "expected_instance",
            "include_nodes",
        ] {
            let mut invalid = args.clone();
            invalid.as_object_mut().unwrap().remove(field);
            assert!(
                Operation::from_parts("plugin_inspect", invalid)
                    .unwrap()
                    .validate()
                    .is_err(),
                "{field}"
            );
        }
        for (field, value) in [
            ("kind", json!("note_effect")),
            ("plugin", json!("Other")),
            ("source", json!("auto")),
            ("source", json!("controller")),
            ("include_context", json!(true)),
            (
                "expected_instance",
                json!("00000000-0000-0000-0000-000000000000"),
            ),
        ] {
            let mut invalid = args.clone();
            invalid[field] = value;
            assert!(
                Operation::from_parts("plugin_inspect", invalid)
                    .unwrap()
                    .validate()
                    .is_err(),
                "{field}"
            );
        }
        assert!(
            Operation::from_parts("plugin_parameters", args)
                .unwrap()
                .validate()
                .is_err()
        );
    }

    #[test]
    fn cv_preset_target_is_a_document_bound_cv_only_read() {
        let args = json!({"kind":"instrument","track":"Scratch CV","plugin":"CV Instrument",
            "source":"dsp","expected_instance":"12345678-1234-1234-1234-123456789ABC",
            "include_nodes":true,"node_scope":"cv_preset_target"});
        let operation = Operation::from_parts("plugin_inspect", args.clone()).unwrap();
        operation.validate().unwrap();
        assert!(operation.is_read_only());
        assert!(operation.requires_explicit_document());
        assert_eq!(operation.wire().1["node_scope"], "cv_preset_target");
        for (field, value) in [
            ("plugin", json!("Other")),
            ("source", json!("controller")),
            ("include_nodes", json!(false)),
            ("include_context", json!(true)),
            ("names", json!(["unchecked"])),
            ("offset", json!(0)),
            ("limit", json!(1)),
        ] {
            let mut invalid = args.clone();
            invalid[field] = value;
            assert!(
                Operation::from_parts("plugin_inspect", invalid)
                    .unwrap()
                    .validate()
                    .is_err(),
                "{field}"
            );
        }
        let mut invalid = args;
        invalid["iid"] = json!("unchecked");
        assert!(Operation::from_parts("plugin_inspect", invalid).is_err());
    }

    #[test]
    fn cv_port_parameters_is_a_document_bound_exact_cv_dsp_inspection() {
        let args = json!({"kind":"instrument","track":"Scratch CV","plugin":"CV Instrument",
            "source":"dsp","expected_instance":"12345678-1234-1234-1234-123456789ABC",
            "include_nodes":true,"node_scope":"cv_port_parameters"});
        let operation = Operation::from_parts("plugin_inspect", args.clone()).unwrap();
        operation.validate().unwrap();
        assert!(operation.is_read_only());
        assert!(operation.requires_explicit_document());
        assert_eq!(operation.wire().1["node_scope"], "cv_port_parameters");
        for field in [
            "kind",
            "track",
            "plugin",
            "source",
            "expected_instance",
            "include_nodes",
        ] {
            let mut invalid = args.clone();
            invalid.as_object_mut().unwrap().remove(field);
            assert!(
                Operation::from_parts("plugin_inspect", invalid)
                    .unwrap()
                    .validate()
                    .is_err(),
                "{field}"
            );
        }
        for (field, value) in [
            ("kind", json!("note_effect")),
            ("plugin", json!("Other")),
            ("source", json!("auto")),
            ("source", json!("controller")),
            ("include_context", json!(true)),
            (
                "expected_instance",
                json!("00000000-0000-0000-0000-000000000000"),
            ),
        ] {
            let mut invalid = args.clone();
            invalid[field] = value;
            assert!(
                Operation::from_parts("plugin_inspect", invalid)
                    .unwrap()
                    .validate()
                    .is_err(),
                "{field}"
            );
        }
        for (field, value) in [
            ("names", json!(["unchecked"])),
            ("offset", json!(0)),
            ("limit", json!(1)),
        ] {
            let mut invalid = args.clone();
            invalid[field] = value;
            assert!(
                Operation::from_parts("plugin_inspect", invalid)
                    .unwrap()
                    .validate()
                    .is_err()
            );
        }
        assert!(
            Operation::from_parts("plugin_parameters", args)
                .unwrap()
                .validate()
                .is_err()
        );
    }

    #[test]
    fn plugin_write_requires_an_expected_class_or_instance() {
        assert!(
            Operation::from_parts(
                "setPluginParam",
                json!({"channel":"a","slot":0,"param":"gain","value":0})
            )
            .is_err()
        );
        let blank = Operation::from_parts(
            "setPluginParam",
            json!({"channel":"a","slot":0,"plugin":"  ","param":"gain","value":0}),
        )
        .unwrap();
        assert!(blank.validate().is_err());
    }

    #[test]
    fn plugin_editor_open_is_a_guarded_finite_mutation() {
        let operation = Operation::from_parts(
            "plugin_editor_open",
            json!({"channel":"Scratch","slot":0,"plugin":"Phase Meter"}),
        )
        .unwrap();
        assert!(operation.validate().is_ok());
        assert!(!operation.is_read_only());
        assert_eq!(operation.wire().0, "pluginEditorOpen");
        for args in [
            json!({"channel":"Scratch","slot":0,"plugin":"  "}),
            json!({"channel":"Scratch","plugin":"Phase Meter"}),
            json!({"kind":"instrument","plugin":"Mojito"}),
        ] {
            let invalid = Operation::from_parts("pluginEditorOpen", args).unwrap();
            assert!(invalid.validate().is_err());
        }
        assert!(
            Operation::from_parts("pluginEditorOpen", json!({"channel":"Scratch","slot":0}))
                .is_err()
        );
        assert!(
            Operation::from_parts(
                "pluginEditorOpen",
                json!({"channel":"Scratch","slot":0,"plugin":"Phase Meter","method":"arbitrary"})
            )
            .is_err()
        );
    }

    #[test]
    fn standard_panner_operations_accept_only_the_four_writable_native_fields() {
        let read = Operation::from_parts("panner_get", json!({"channel":"Scratch"})).unwrap();
        assert!(read.validate().is_ok());
        assert!(read.is_read_only());
        assert_eq!(read.wire().0, "panner");
        for param in ["stereoMode", "panX1", "panX2", "panWidth"] {
            let write = Operation::from_parts(
                "panner_set",
                json!({"channel":"Scratch","param":param,"value":0.5}),
            )
            .unwrap();
            assert!(write.validate().is_ok());
            assert!(!write.is_read_only());
            assert_eq!(write.wire().0, "setPanner");
            assert_eq!(write.wire().1["param"], param);
        }
        for args in [
            json!({"channel":"Scratch","param":"pannerType","value":0.5}),
            json!({"channel":"Scratch","param":"gain","value":0.5}),
            json!({"channel":"Scratch","param":"panWidth","value":"0.5"}),
            json!({"channel":"Scratch","param":"panWidth","value":0.5,"method":"arbitrary"}),
        ] {
            assert!(Operation::from_parts("panner_set", args).is_err());
        }
        let blank = Operation::from_parts("panner", json!({"channel":"  "})).unwrap();
        assert!(blank.validate().is_err());
        let nonfinite = Operation::SetPanner(PannerSet {
            channel: "Scratch".into(),
            param: PannerField::PanWidth,
            value: f64::NAN,
        });
        assert!(nonfinite.validate().is_err());
    }

    #[test]
    fn splitter_operations_have_finite_fields_and_canonical_wire_names() {
        let query = Operation::from_parts("splitters_list", json!({"channel":"Scratch"})).unwrap();
        assert!(query.validate().is_ok());
        assert!(query.is_read_only());
        assert_eq!(
            query.wire(),
            ("splitters".into(), json!({"channel":"Scratch"}))
        );
        for param in [
            "numOutputs",
            "splitMode",
            "gain[1]",
            "gain[2]",
            "gain[3]",
            "gain[4]",
            "gain[5]",
            "mute[1]",
            "mute[2]",
            "mute[3]",
            "mute[4]",
            "mute[5]",
            "splitFreq[1]",
            "splitFreq[2]",
            "splitFreq[3]",
            "splitFreq[4]",
        ] {
            let value = if param == "numOutputs" { 2.0 } else { 0.0 };
            let operation = Operation::from_parts(
                "splitter_set",
                json!({"channel":"Scratch","node":"Node01","label":"Splitter 1","param":param,"value":value}),
            )
            .unwrap();
            assert!(operation.validate().is_ok(), "{param}");
            assert!(!operation.is_read_only());
            assert_eq!(operation.wire().0, "setSplitter");
            assert_eq!(operation.wire().1["param"], param);
        }
        for param in [
            "gain[0]",
            "gain[6]",
            "mute[6]",
            "splitFreq[5]",
            "color",
            "bypass",
        ] {
            assert!(Operation::from_parts(
                "splitter_set",
                json!({"channel":"Scratch","node":"Node01","label":"Splitter 1","param":param,"value":0}),
            ).is_err());
        }
        for invalid in [
            json!({"channel":"Scratch","node":"Node01","param":"splitMode","value":0}),
            json!({"channel":"Scratch","label":"Splitter 1","param":"splitMode","value":0}),
            json!({"channel":"Scratch","node":"Node01","label":"Splitter 1","param":"mute[1]","value":true}),
            json!({"channel":"Scratch","node":"Node01","label":"Splitter 1","param":"splitMode","value":0,"method":"unchecked"}),
        ] {
            assert!(Operation::from_parts("setSplitter", invalid).is_err());
        }
    }

    #[test]
    fn splitter_values_enforce_integer_switches_and_finite_native_numbers() {
        for (param, valid, invalid) in [
            ("numOutputs", vec![2.0, 5.0], vec![1.0, 6.0, 2.5]),
            ("splitMode", vec![0.0, 2.0], vec![-1.0, 3.0, 0.5]),
            ("mute[1]", vec![0.0, 1.0], vec![-1.0, 2.0, 0.5]),
            ("mute[5]", vec![0.0, 1.0], vec![-1.0, 2.0, 0.5]),
        ] {
            for (values, expected) in [(valid, true), (invalid, false)] {
                for value in values {
                    let operation = Operation::from_parts(
                        "setSplitter",
                        json!({"channel":"Scratch","node":"Node01","label":"Splitter 1","param":param,"value":value}),
                    ).unwrap();
                    assert_eq!(operation.validate().is_ok(), expected, "{param}: {value}");
                }
            }
        }
        for param in [SplitterParam::Gain1, SplitterParam::SplitFreq4] {
            for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                let operation = Operation::SetSplitter(SplitterSet {
                    channel: "Scratch".into(),
                    node: "Node01".into(),
                    label: "Splitter 1".into(),
                    param,
                    value,
                });
                assert!(operation.validate().is_err());
            }
        }
    }

    #[test]
    fn splitter_targets_require_bounded_names_and_a_literal_node_child() {
        for channel in ["".to_owned(), "  ".into(), "x\0y".into(), "x".repeat(257)] {
            let query = Operation::from_parts("splitters", json!({"channel":channel})).unwrap();
            assert!(query.validate().is_err());
        }
        for field in ["channel", "node", "label"] {
            for value in ["".to_owned(), "  ".into(), "x\0y".into(), "x".repeat(257)] {
                let mut args = json!({"channel":"Scratch","node":"Node01","label":"Splitter 1","param":"splitMode","value":0});
                args[field] = json!(value);
                let operation = Operation::from_parts("setSplitter", args).unwrap();
                assert!(operation.validate().is_err(), "{field}");
            }
        }
        let path = Operation::from_parts(
            "setSplitter",
            json!({"channel":"Scratch","node":"../Node01","label":"Splitter 1","param":"splitMode","value":0}),
        ).unwrap();
        assert!(path.validate().is_err());
    }

    #[test]
    fn plugin_target_slots_match_the_native_bank_boundaries() {
        let cases = [
            (None, None, false),
            (None, Some(0), true),
            (None, Some(15), true),
            (None, Some(16), false),
            (Some("effect"), None, false),
            (Some("effect"), Some(15), true),
            (Some("effect"), Some(16), false),
            (Some("note_effect"), None, true),
            (Some("note_effect"), Some(15), true),
            (Some("note_effect"), Some(16), false),
            (Some("mix_fx"), None, true),
            (Some("mix_fx"), Some(0), true),
            (Some("mix_fx"), Some(1), false),
            (Some("panner"), None, true),
            (Some("panner"), Some(0), true),
            (Some("panner"), Some(1), false),
            (Some("instrument"), None, true),
            (Some("instrument"), Some(0), true),
            (Some("instrument"), Some(1), false),
        ];
        for name in [
            "pluginParams",
            "pluginInspect",
            "pluginEditorOpen",
            "setPluginParam",
        ] {
            for (kind, slot, valid) in cases {
                let mut args = json!({"channel":"Scratch","track":"Keys","kind":kind,"slot":slot,"plugin":"Expected class"});
                if name == "setPluginParam" {
                    args["param"] = json!("gain");
                    args["value"] = json!(0.5);
                }
                let operation = Operation::from_parts(name, args).unwrap();
                assert_eq!(
                    operation.validate().is_ok(),
                    valid,
                    "{name}, {kind:?}, {slot:?}"
                );
            }
        }
    }

    #[test]
    fn null_optional_arguments_do_not_reach_host() {
        let op = Operation::from_parts("setTransport", json!({"tempo":120})).unwrap();
        assert_eq!(op.wire().1, json!({"tempo":120.0}));
    }

    #[test]
    fn native_pages_and_instance_guards_are_bounded_before_dispatch() {
        let base = json!({"channel":"Scratch","slot":0,"plugin":"Pro EQ"});
        for extra in [
            json!({"limit":0}),
            json!({"limit":129}),
            json!({"offset":1000001}),
            json!({"names":["gain"],"limit":64}),
            json!({"expected_instance":"not-a-uuid"}),
        ] {
            let mut args = base.clone();
            args.as_object_mut()
                .unwrap()
                .extend(extra.as_object().unwrap().clone());
            assert!(
                Operation::from_parts("pluginParams", args)
                    .unwrap()
                    .validate()
                    .is_err()
            );
        }
        let mut valid = base;
        valid["limit"] = json!(128);
        valid["offset"] = json!(64);
        valid["source"] = json!("dsp");
        valid["expected_instance"] = json!("12345678-1234-1234-1234-123456789ABC");
        assert!(
            Operation::from_parts("pluginParams", valid)
                .unwrap()
                .validate()
                .is_ok()
        );
        assert!(
            Operation::from_parts(
                "pluginParams",
                json!({"channel":"Scratch","slot":0,"source":"arbitrary_interface"})
            )
            .is_err()
        );
    }

    #[test]
    fn choices_are_read_only_and_reject_unbounded_or_arbitrary_calls() {
        let op = Operation::from_parts("plugin_parameter_choices", json!({"channel":"Scratch","slot":0,"plugin":"External Effect Mono","param":"sendPort","limit":64})).unwrap();
        assert!(op.is_read_only());
        assert!(op.validate().is_ok());
        assert_eq!(op.wire().0, "pluginChoices");
        for extra in [
            json!({"limit":129}),
            json!({"param":""}),
            json!({"param":"x\0y"}),
            json!({"offset":1000001}),
        ] {
            let mut args = op.wire().1;
            args.as_object_mut()
                .unwrap()
                .extend(extra.as_object().unwrap().clone());
            assert!(
                Operation::from_parts("pluginChoices", args)
                    .unwrap()
                    .validate()
                    .is_err()
            );
        }
        assert!(
            Operation::from_parts(
                "pluginChoices",
                json!({"channel":"Scratch","slot":0,"param":"sendPort","method":"arbitrary"})
            )
            .is_err()
        );
    }

    #[test]
    fn request_with_expected_document_deserializes() {
        let request: Request = serde_json::from_value(json!({
            "operation":"setChannel","args":{"channel":"a","field":"mute","value":true},
            "expected_document":"session:1"
        }))
        .unwrap();
        assert_eq!(request.expected_document.as_deref(), Some("session:1"));
    }

    #[test]
    fn public_time_and_loop_values_translate_to_the_host_contract() {
        let position =
            Operation::from_parts("setTransport", json!({"position":"9.1.1.0","loop":true}))
                .unwrap();
        assert_eq!(
            position.wire().1,
            json!({"positionBars":"9.1.1.0","loop":true})
        );
        let loop_set =
            Operation::from_parts("setLoop", json!({"start":0,"end":4,"enabled":false})).unwrap();
        assert_eq!(
            loop_set.wire().1,
            json!({"start":0.0,"end":4.0,"enable":false})
        );
    }
    #[test]
    fn chorder_gui_edit_has_one_boolean_role_and_no_caller_matching_policy() {
        let base = json!({"track":"Scratch","slot":0,"enabled":true,
            "expected_instance":"12345678-1234-1234-1234-123456789ABC"});
        for enabled in [false, true] {
            let mut args = base.clone();
            args["enabled"] = json!(enabled);
            let op = Operation::from_parts("chorder_autofill_set", args.clone()).unwrap();
            assert!(op.validate().is_ok());
            assert!(!op.is_read_only());
            assert_eq!(op.wire(), ("editChorderAutofill".into(), args));
        }
        for extra in [
            json!({"enabled":null}),
            json!({"enabled":1}),
            json!({"enabled":"true"}),
            json!({"track":""}),
            json!({"track":"x\0y"}),
            json!({"slot":16}),
            json!({"slot":-1}),
            json!({"expected_instance":"00000000-0000-0000-0000-000000000000"}),
            json!({"expected_instance":"12345678-1234-1234-1234-123456789abc"}),
            json!({"source":"dsp"}),
            json!({"param":"autofill"}),
            json!({"plugin":"Chorder"}),
            json!({"kind":"note_effect"}),
            json!({"path":"autofill"}),
            json!({"value":1}),
        ] {
            let mut args = base.clone();
            args.as_object_mut()
                .unwrap()
                .extend(extra.as_object().unwrap().clone());
            assert!(
                Operation::from_parts("chorder_autofill_set", args)
                    .and_then(|op| op.validate())
                    .is_err()
            );
        }
        for missing in ["track", "slot", "enabled", "expected_instance"] {
            let mut args = base.clone();
            args.as_object_mut().unwrap().remove(missing);
            assert!(Operation::from_parts("chorder_autofill_set", args).is_err());
        }
    }

    #[test]
    fn chord_note_is_closed_bounded_and_serializes_without_selection_or_names() {
        let target = json!({"track":"Scratch","slot":0,"expected_instance":"12345678-1234-1234-1234-123456789ABC"});
        for expected in [0, 60, 127] {
            for output in [0, 60, 127] {
                for enabled in [false, true] {
                    let mut args = target.clone();
                    args["change"] = json!({"kind":"chord_note","expected_input_pitch":expected,"output_pitch":output,"enabled":enabled});
                    let operation =
                        Operation::from_parts("chorder_learning_set", args.clone()).unwrap();
                    operation.validate().unwrap();
                    assert!(!operation.is_read_only());
                    assert!(operation.requires_explicit_document());
                    assert_eq!(operation.wire(), ("chorderLearningSet".into(), args));
                }
            }
        }
    }

    #[test]
    fn chord_note_rejects_unbounded_missing_boolean_and_cross_variant_arguments() {
        let valid = json!({"track":"Scratch","slot":0,"expected_instance":"12345678-1234-1234-1234-123456789ABC",
            "change":{"kind":"chord_note","expected_input_pitch":60,"output_pitch":0,"enabled":true}});
        for key in ["expected_input_pitch", "output_pitch"] {
            for value in [
                Value::Null,
                json!(false),
                json!("0"),
                json!(0.0),
                json!(-1),
                json!(128),
                json!({}),
                json!([]),
            ] {
                let mut bad = valid.clone();
                bad["change"][key] = value;
                assert!(
                    Operation::from_parts("chorder_learning_set", bad).is_err(),
                    "{key}"
                );
            }
        }
        for key in ["expected_input_pitch", "output_pitch", "enabled"] {
            let mut bad = valid.clone();
            bad["change"].as_object_mut().unwrap().remove(key);
            assert!(Operation::from_parts("chorder_learning_set", bad).is_err());
        }
        for key in [
            "pitch",
            "param",
            "path",
            "source",
            "native_json",
            "eval",
            "max_views",
            "kind2",
        ] {
            let mut bad = valid.clone();
            bad["change"][key] = json!(0);
            assert!(Operation::from_parts("chorder_learning_set", bad).is_err());
        }
        for value in [Value::Null, json!(0), json!(1), json!("true")] {
            let mut bad = valid.clone();
            bad["change"]["enabled"] = value;
            assert!(Operation::from_parts("chorder_learning_set", bad).is_err());
        }
        for kind in ["learn_mode", "input_pitch", "chord_note2"] {
            let mut bad = valid.clone();
            bad["change"]["kind"] = json!(kind);
            assert!(Operation::from_parts("chorder_learning_set", bad).is_err());
        }
        let invalid = Operation::ChorderLearningSet(ChorderLearningSet {
            track: "Scratch".into(),
            slot: 0,
            expected_instance: "12345678-1234-1234-1234-123456789ABC".into(),
            change: ChorderLearningChange::ChordNote {
                expected_input_pitch: ChorderMidiPitch(128),
                output_pitch: ChorderMidiPitch(0),
                enabled: true,
            },
        });
        assert!(invalid.validate().is_err());
    }

    #[test]
    fn chord_note_schema_has_only_required_finite_fields_and_boolean_state() {
        let schema = serde_json::to_value(schemars::schema_for!(ChorderLearningSet)).unwrap();
        let variants = schema["$defs"]["ChorderLearningChange"]["oneOf"]
            .as_array()
            .unwrap();
        assert_eq!(variants.len(), 3);
        let note = variants
            .iter()
            .find(|v| v["properties"]["kind"]["const"] == "chord_note")
            .unwrap();
        assert_eq!(note["additionalProperties"], false);
        assert_eq!(note["properties"].as_object().unwrap().len(), 4);
        for key in ["kind", "expected_input_pitch", "output_pitch", "enabled"] {
            assert!(note["required"].as_array().unwrap().contains(&json!(key)));
        }
        assert_eq!(note["properties"]["enabled"]["type"], "boolean");
        assert_eq!(schema["$defs"]["ChorderMidiPitch"]["type"], "integer");
        assert_eq!(schema["$defs"]["ChorderMidiPitch"]["minimum"], 0);
        assert_eq!(schema["$defs"]["ChorderMidiPitch"]["maximum"], 127);
    }
}
