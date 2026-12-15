// The host marshals the already resolved device; JSON carries only finite data.
class NativePluginControls {
    constructor(component) { this.component = component; }

    parse(text) {
        if (typeof text !== "string" || text.length > 262144) throw new Error("invalid native response size");
        const value = JSON.parse(text);
        if (!value || typeof value !== "object" || Array.isArray(value) || typeof value.ok !== "boolean") throw new Error("invalid native response object");
        return value;
    }

    context() {
        const bridge = this.component.bridge;
        return bridge && typeof bridge.context === "function" ? bridge.context() : null;
    }

    sameContext(before) {
        if (!before || before.open !== true || typeof before.document !== "string" || !before.document || typeof before.session !== "string" || !before.session) return false;
        const after = this.context();
        return !!after && before.open === true && after.open === true && before.document === after.document && before.session === after.session;
    }

    numericEditRequest(request) {
        return Object.keys(request).length === 4
            && Object.keys(request).every(key => ["operation", "param", "value", "expected_instance"].indexOf(key) >= 0)
            && typeof request.param === "string" && !!request.param && request.param.length <= 512 && request.param.indexOf("\0") < 0
            && (request.value === 0 || request.value === 1)
            && typeof request.expected_instance === "string"
            && /^[0-9A-F]{8}-[0-9A-F]{4}-[0-9A-F]{4}-[0-9A-F]{4}-[0-9A-F]{12}$/.test(request.expected_instance)
            && request.expected_instance !== "00000000-0000-0000-0000-000000000000";
    }

    numericEditPhase(phase) {
        return ["prepared", "begin_dispatched", "value_dispatched", "end_dispatched", "closed_checked"].indexOf(phase) >= 0;
    }

    numericEditResult(result) {
        if (result.ok === false)
            return ["not_applied", "unknown"].indexOf(result.outcome) >= 0
                && (result.edit_phase === undefined || this.numericEditPhase(result.edit_phase))
                && (result.outcome !== "not_applied" || result.edit_phase === undefined || result.edit_phase === "prepared")
                && result.error && typeof result.error === "object" && !Array.isArray(result.error)
                && typeof result.error.code === "string" && typeof result.error.message === "string";
        return result.ok === true && result.outcome === "observed" && result.source === "dsp" && result.edit_phase === "closed_checked"
            && typeof result.verified === "boolean"
            && result.before && typeof result.before === "object" && !Array.isArray(result.before)
            && result.after && typeof result.after === "object" && !Array.isArray(result.after);
    }

    scopeCapturePageRequest(page) {
        if (!page || typeof page !== "object") return false;
        const guarded = page.expected_capture_sha256 !== undefined;
        return this.guiExact(page, guarded ? ["offset", "expected_capture_sha256"] : ["offset"])
            && Number.isInteger(page.offset) && page.offset >= 0 && page.offset < 80000
            && (guarded ? typeof page.expected_capture_sha256 === "string"
                && /^[0-9a-f]{64}$/.test(page.expected_capture_sha256) : page.offset === 0);
    }

    scopeCaptureReply(result, request) {
        let samples = result.window_samples;
        if (result.source !== "held_scope_dsp" || !this.guiExact(result.lanes, ["a", "b", "c"])) return false;
        if (request) {
            const page = result.page;
            if (![800, 80000].includes(samples) || request.offset >= samples
                || !this.guiExact(page, ["offset", "sample_count", "next_offset", "capture_sha256"])) return false;
            const end = Math.min(request.offset + 2000, samples);
            if (page.offset !== request.offset || page.sample_count !== end - request.offset
                || page.next_offset !== (end < samples ? end : null)
                || typeof page.capture_sha256 !== "string" || !/^[0-9a-f]{64}$/.test(page.capture_sha256)
                || (request.expected_capture_sha256 !== undefined
                    && page.capture_sha256 !== request.expected_capture_sha256)) return false;
            samples = page.sample_count;
        } else if (samples !== 800 || result.page !== undefined) {
            return false;
        }
        return ["a", "b", "c"].every(channel => Array.isArray(result.lanes[channel])
            && result.lanes[channel].length === samples && result.lanes[channel].every(Number.isFinite));
    }

    guiExact(value, fields) {
        return value && typeof value === "object" && !Array.isArray(value) && Object.keys(value).length === fields.length
            && fields.every(key => Object.prototype.hasOwnProperty.call(value, key));
    }

    guiInteger(value, min, max) {
        return typeof value === "number" && isFinite(value) && Math.floor(value) === value && value >= min && value <= max;
    }

    externalMenuRequest(request) {
        const fields = ["operation", "port", "expected_instance"];
        const supplied = request && Object.prototype.hasOwnProperty.call(request, "provenance");
        if (supplied) fields.push("provenance");
        const querySupplied = request && Object.prototype.hasOwnProperty.call(request, "include_check_only");
        if (querySupplied) fields.push("include_check_only");
        return (!querySupplied || typeof request.include_check_only === "boolean") && (request.include_check_only !== true || request.provenance === true && request.port === "send") && this.guiExact(request, fields) && (!supplied || typeof request.provenance === "boolean")
            && (request.provenance !== true || request.port === "send")
            && request.operation === "external_port_menu" && ["send", "return"].indexOf(request.port) >= 0
            && typeof request.expected_instance === "string" && /^[0-9A-F]{8}(?:-[0-9A-F]{4}){3}-[0-9A-F]{12}$/.test(request.expected_instance)
            && request.expected_instance !== "00000000-0000-0000-0000-000000000000";
    }

    externalMenuFailure(dispatched, result) {
        const refused = result && result.ok === false && result.outcome === "not_applied"
            && Object.keys(result).every(key => ["ok", "outcome", "error", "menu_phase"].indexOf(key) >= 0)
            && this.guiExact(result.error, ["code", "message"]) && typeof result.error.code === "string" && result.error.code.length > 0 && result.error.code.length <= 64
            && typeof result.error.message === "string" && result.error.message.length <= 512
            && (result.menu_phase === undefined || result.menu_phase === "prepared");
        const outcome = !dispatched || refused ? "not_applied" : "unknown";
        return { ok: false, outcome, native_outcome: outcome, error: { code: "external_menu_unconfirmed", message: "The exact External menu lifecycle observation was not established" } };
    }

    externalMenuTextBytes(value) {
        let size = 0;
        for (let i = 0; i < value.length; i++) {
            const c = value.charCodeAt(i);
            if (c < 128) size++;
            else if (c < 2048) size += 2;
            else if (c >= 55296 && c <= 56319) {
                const next = value.charCodeAt(++i);
                if (!(next >= 56320 && next <= 57343)) return Infinity;
                size += 4;
            } else if (c >= 56320 && c <= 57343) return Infinity;
            else size += 3;
        }
        return size;
    }

    externalMenuObjectId(id, plugin) {
        if (id === plugin) return true;
        const prefix = "External Effect Stereo ";
        if (plugin !== "External Effect Stereo" || typeof id !== "string" || !id.startsWith(prefix)) return false;
        const suffix = id.slice(prefix.length);
        return /^(?:[2-9]|[1-9][0-9]{1,4})$/.test(suffix) && Number(suffix) <= 65535;
    }

    externalMenuResult(result, request) {
        const fields = ["ok", "outcome", "operation", "instance", "source", "port", "parameter", "menu_class", "rows", "coverage", "menu_phase", "lifecycle",
            "selection_authority", "selection_calls", "scope", "persistence_verified", "audio_verified", "value_semantics"];
        if (request.provenance === true) fields.push("provenance");
        if (request.include_check_only === true) fields.push("check_only");
        const hasHeldRoute = result && Object.prototype.hasOwnProperty.call(result, "held_send_route");
        if (hasHeldRoute) fields.push("held_send_route");
        const classes = { "873281D9-58DE-4B2D-B3BD-528F549B1AD9": "External Effect Mono", "889DD9F8-14F0-44A5-BCEE-0F2B157FC5D4": "External Effect Stereo" };
        const uuid = value => typeof value === "string" && /^[0-9A-F]{8}(?:-[0-9A-F]{4}){3}-[0-9A-F]{12}$/.test(value) && value !== "00000000-0000-0000-0000-000000000000";
        if (!this.guiExact(result, fields) || result.ok !== true || result.outcome !== "observed" || result.operation !== "external_port_menu"
            || result.source !== "controller" || result.port !== request.port || result.menu_phase !== "closed_checked"
            || result.scope !== "exact_external_parameter_menu_read" || result.selection_authority !== false || result.selection_calls !== 0
            || result.persistence_verified !== false || result.audio_verified !== false || result.value_semantics !== "sequential_menu_materialization"
            || !uuid(result.menu_class) || !this.guiExact(result.instance, ["object_uid", "class_uid", "native_class", "object_id"])
            || result.instance.object_uid !== request.expected_instance || !uuid(result.instance.object_uid) || !classes[result.instance.class_uid]
            || result.instance.native_class !== "AudioEffect" || !this.externalMenuObjectId(result.instance.object_id, classes[result.instance.class_uid])
            || !this.guiExact(result.parameter, ["name", "tag"]) || result.parameter.name !== (request.port === "send" ? "sendPort" : "receivePort")
            || result.parameter.tag !== (request.port === "send" ? 102 : 103)
            || !this.guiExact(result.lifecycle, ["construct_calls", "build_calls", "owned_menu_references_released", "root_menu_final_release_count", "builder_final_release_count", "post_cleanup_binding_checked", "nested_callbacks"])
            || result.lifecycle.construct_calls !== 1 || result.lifecycle.build_calls !== 1 || result.lifecycle.owned_menu_references_released !== true
            || result.lifecycle.root_menu_final_release_count !== 0 || result.lifecycle.builder_final_release_count !== 0 || result.lifecycle.post_cleanup_binding_checked !== true
            || result.lifecycle.nested_callbacks !== "not counted; prepare/build/extension/cleanup may reenter"
            || !Array.isArray(result.rows) || result.rows.length > 256
            || !this.guiExact(result.coverage, ["complete", "max_rows", "max_depth", "max_total_text_bytes", "max_text_bytes_each", "row_count"])
            || result.coverage.complete !== true || result.coverage.max_rows !== 256 || result.coverage.max_depth !== 4
            || result.coverage.max_total_text_bytes !== 32768 || result.coverage.max_text_bytes_each !== 1024 || result.coverage.row_count !== result.rows.length) return false;
        if (hasHeldRoute) {
            const route = result.held_send_route;
            if (request.port !== "send" || result.instance.class_uid !== "889DD9F8-14F0-44A5-BCEE-0F2B157FC5D4"
                || !this.guiExact(route, ["assigned", "stable", "guard_observations"])
                || typeof route.assigned !== "boolean" || route.stable !== true
                || !this.guiInteger(route.guard_observations, 1, 1000000)) return false;
        }
        if (request.provenance === true && (result.instance.class_uid !== "889DD9F8-14F0-44A5-BCEE-0F2B157FC5D4"
            || request.port !== "send" || !this.externalMenuProvenance(result.provenance, result.rows))) return false;
        if (request.include_check_only === true && (!this.externalMenuCheckOnly(result.check_only, result.provenance) || result.instance.class_uid !== "889DD9F8-14F0-44A5-BCEE-0F2B157FC5D4" || request.port !== "send")) return false;
        const parents = { "": { next: 0, submenu: true } };
        let previous = [], textBytes = 0;
        for (const row of result.rows) {
            if (!this.guiExact(row, ["path", "name", "title", "category", "checked", "enabled", "has_submenu", "handler_present", "kind"])
                || !Array.isArray(row.path) || row.path.length < 1 || row.path.length > 4 || !row.path.every(n => this.guiInteger(n, 0, 255))) return false;
            const path = row.path, parent = parents[path.slice(0, -1).join("/")];
            let order = 0;
            for (let i = 0; i < Math.min(path.length, previous.length); i++) { if (path[i] !== previous[i]) { order = path[i] > previous[i] ? 1 : -1; break; } }
            if (order === 0) order = path.length > previous.length ? 1 : -1;
            if (previous.length && order <= 0 || !parent || !parent.submenu || path[path.length - 1] !== parent.next) return false;
            parent.next++;
            if (typeof row.has_submenu !== "boolean" || row.kind !== (row.has_submenu ? "submenu" : "opaque")) return false;
            parents[path.join("/")] = { next: 0, submenu: row.has_submenu };
            previous = path;
            for (const key of ["checked", "enabled", "handler_present"]) if (row[key] !== null && typeof row[key] !== "boolean") return false;
            for (const key of ["name", "title", "category"]) if (row[key] !== null) {
                if (typeof row[key] !== "string") return false;
                const size = this.externalMenuTextBytes(row[key]);
                if (size > 1024 || (textBytes += size) > 32768) return false;
            }
        }
        return true;
    }

    externalMenuCheckOnly(value, provenance) {
        if (!this.guiExact(value, ["leaves","flags","category_query_calls","check_only_calls","selection_calls","execution_calls","scope","read_only_intent","atomic_snapshot","global_command_filter_checked","menu_data_typed_values_observed"])
            || value.flags !== 1 || value.category_query_calls !== 2 || value.check_only_calls !== 2 || value.selection_calls !== 0 || value.execution_calls !== 0
            || value.scope !== "fixed_stereo_send_public_check_only" || value.read_only_intent !== true || value.atomic_snapshot !== false || value.global_command_filter_checked !== false || value.menu_data_typed_values_observed !== false
            || !Array.isArray(value.leaves) || value.leaves.length !== 2 || !provenance || !Array.isArray(provenance.leaves) || provenance.leaves.length !== 2) return false;
        return value.leaves.every((q,i) => this.guiExact(q,["path","raw_category","raw_check_only"]) && JSON.stringify(q.path)===JSON.stringify([i])
            && this.guiInteger(q.raw_category,1,255) && this.guiInteger(q.raw_check_only,0,255)
            && ["handler_matches_builder","data_handler_matches_builder","data_builder_matches_builder","data_parameter_is_selected"].every(k => provenance.leaves[i][k] === true)
            && JSON.stringify(provenance.leaves[i].original_is_selected)==="[true]" && JSON.stringify(provenance.leaves[i].original_end)==='{"kind":"self_reference"}');
    }

    externalMenuProvenance(value, rows) {
        if (!this.guiExact(value, ["leaves", "menu_data_typed_values_observed", "selection_authority", "selection_calls", "proof_scope", "read_only_intent", "atomic_snapshot", "continuous_active_mixer_membership_verified"])
            || value.menu_data_typed_values_observed !== false || value.selection_authority !== false || value.selection_calls !== 0
            || value.proof_scope !== "held_target_sequential_read_only" || value.read_only_intent !== true
            || value.atomic_snapshot !== false || value.continuous_active_mixer_membership_verified !== false
            || !Array.isArray(rows) || rows.length !== 4 || !Array.isArray(value.leaves) || value.leaves.length !== 2) return false;
        for (let i = 2; i < 4; i++) {
            const r = rows[i];
            if (!r || JSON.stringify(r.path) !== JSON.stringify([i]) || r.name !== (i === 2 ? "" : "Setup")
                || r.title !== (i === 2 ? "-" : "오디오 I/O 설정") || r.category !== (i === 2 ? "" : "Console")
                || r.checked !== false || r.enabled !== true || r.handler_present !== (i === 3) || r.has_submenu !== false) return false;
        }
        for (let i = 0; i < 2; i++) {
            const r = rows[i], p = value.leaves[i];
            if (!r || JSON.stringify(r.path) !== JSON.stringify([i]) || r.name !== String(i)
                || r.title !== (i === 0 ? "없음" : "메인 - 1 + 2") || r.category !== "Param"
                || r.checked !== (i === 0) || r.enabled !== true || r.handler_present !== true || r.has_submenu !== false
                || !this.guiExact(p, ["path", "handler_matches_builder", "data_handler_matches_builder", "data_builder_matches_builder", "data_parameter_is_selected", "original_is_selected", "original_end"])
                || JSON.stringify(p.path) !== JSON.stringify([i])
                || ["handler_matches_builder", "data_handler_matches_builder", "data_builder_matches_builder", "data_parameter_is_selected"].some(k => typeof p[k] !== "boolean")
                || !Array.isArray(p.original_is_selected) || p.original_is_selected.length < 1 || p.original_is_selected.length > 8 || p.original_is_selected.some(v => typeof v !== "boolean")) return false;
            const e = p.original_end;
            if (!e || typeof e !== "object" || Array.isArray(e)) return false;
            if (e.kind === "cycle") {
                if (!this.guiExact(e, ["kind", "index"]) || !this.guiInteger(e.index, 0, p.original_is_selected.length - 2)) return false;
            } else if (!this.guiExact(e, ["kind"]) || ["self_reference", "missing_original", "limit"].indexOf(e.kind) < 0
                || (e.kind === "limit" && p.original_is_selected.length !== 8)
                || (e.kind !== "limit" && p.original_is_selected.length >= 8)) return false;
        }
        return true;
    }

    rumbleParametersRequest(request) {
        return this.guiExact(request,["operation","expected_instance"]) && request.operation === "rumble_parameters_read"
            && typeof request.expected_instance === "string" && /^[0-9A-F]{8}(?:-[0-9A-F]{4}){3}-[0-9A-F]{12}$/.test(request.expected_instance)
            && request.expected_instance !== "00000000-0000-0000-0000-000000000000";
    }

    rumbleParametersFailure() {
        return {ok:false,outcome:"not_applied",native_outcome:"not_applied",mutation_capability:false,can_set_via_this_action:false,selection_authority:false,atomic_snapshot:false,audio_verified:false,persistence_verified:false,
            error:{code:"rumble_controller_parameters_unavailable",message:"The bounded Rumble controller-parameter observation was not established"}};
    }

    rumbleParametersNumber(value) {
        if (!value || typeof value !== "object") return null;
        const tag=this.guiInteger(value.variant_tag,-32768,32767);
        if (value.status === "unavailable") {
            if (!this.guiExact(value,["status","variant_tag","reason"])) return null;
            return value.reason === "missing" ? value.variant_tag === null ? false : null
                : (value.reason === "not_numeric" || value.reason === "non_finite") && tag ? false : null;
        }
        if (value.status !== "observed" || !tag) return null;
        if (value.kind === "float64") return this.guiExact(value,["status","variant_tag","kind","bits_hex"]) && typeof value.bits_hex === "string" && /^[0-9a-f]{16}$/.test(value.bits_hex)
            && (parseInt(value.bits_hex.slice(0,3),16) & 2047) !== 2047 ? true : null;
        if (value.kind !== "integer" || !this.guiExact(value,["status","variant_tag","kind","decimal"]) || typeof value.decimal !== "string" || !/^(0|-?[1-9][0-9]*)$/.test(value.decimal)) return null;
        const negative=value.decimal.charAt(0)==="-",digits=negative?value.decimal.slice(1):value.decimal;
        return digits.length < 19 || digits.length === 19 && digits <= (negative?"9223372036854775808":"9223372036854775807") ? true : null;
    }

    rumbleParametersNormalized(value) {
        if (this.guiExact(value,["status","bits_hex"]) && value.status === "observed" && typeof value.bits_hex === "string" && /^[0-9a-f]{8}$/.test(value.bits_hex))
            return (parseInt(value.bits_hex.slice(0,3),16) & 2040) !== 2040 ? true : null;
        return this.guiExact(value,["status","reason"]) && value.status === "unavailable" && (value.reason === "not_applicable" || value.reason === "non_finite") ? false : null;
    }

    rumbleParametersName(name) {
        if (typeof name !== "string" || !name || name.indexOf("\0")>=0) return false;
        let bytes=0;
        for(let i=0;i<name.length;i++) {
            const c=name.charCodeAt(i);
            if(c>=55296 && c<=56319) {const next=name.charCodeAt(++i);if(!(next>=56320 && next<=57343))return false;bytes+=4;}
            else if(c>=56320 && c<=57343)return false;
            else bytes+=c<128?1:c<2048?2:3;
        }
        return bytes<=128;
    }

    rumbleParametersDescription(value) {
        if (!this.guiExact(value,["name","tag","kind","enabled","read_only","current","min","max","default","normalized","support"])
            || !this.rumbleParametersName(value.name) || !this.guiInteger(value.tag,-2147483648,2147483647) || !this.guiInteger(value.kind,-2147483648,2147483647)
            || typeof value.enabled !== "boolean" || typeof value.read_only !== "boolean" || !this.guiExact(value.support,["raw_number","normalized"])
            || typeof value.support.raw_number !== "boolean" || typeof value.support.normalized !== "boolean") return null;
        const current=this.rumbleParametersNumber(value.current),normalized=this.rumbleParametersNormalized(value.normalized);
        if (current === null || normalized === null || ["min","max","default"].some(k=>this.rumbleParametersNumber(value[k])===null)) return null;
        const eligible=current && [0,1,2,4,9].indexOf(value.kind)>=0 && value.enabled && !value.read_only;
        if (value.support.raw_number && !eligible || value.support.normalized && !(eligible && normalized)) return null;
        return current;
    }

    rumbleParametersResult(value,request) {
        const fields=["ok","outcome","operation","schema","instance","source","scope","controllers","models_sha256","before_after_model_ids_equal","census_complete","parameter_lists_complete","access_metadata_complete","current_values_complete","serialized_name_coverage_complete","reported_parameter_count","enumerated_parameter_count","descriptor_budget_exceeded","value_semantics","mutation_capability","can_set_via_this_action","selection_authority","atomic_snapshot","audio_verified","persistence_verified"];
        if (!this.guiExact(value,fields) || this.rumbleSerializationBytes(Object.assign({},value,{plugin:"Rumble Native",native_outcome:"observed"}))>262144
            || value.ok !== true || value.outcome !== "observed" || value.operation !== "rumble_parameters_read" || value.schema !== "rumble_controller_parameters_v1"
            || value.source !== "component_alias_fixed_controllers" || value.scope !== "fixed_immediate_controller_parameter_lists" || value.before_after_model_ids_equal !== true || value.value_semantics !== "sequential_snapshot"
            || ["mutation_capability","can_set_via_this_action","selection_authority","atomic_snapshot","audio_verified","persistence_verified"].some(k=>value[k]!==false)
            || !this.guiExact(value.instance,["object_uid","class_uid","native_class","object_id"]) || value.instance.object_uid !== request.expected_instance
            || value.instance.class_uid !== "B9D7536C-A010-457D-A182-36E5531164C9" || value.instance.native_class !== "AudioEffect" || value.instance.object_id !== "Rumble Native"
            || typeof value.models_sha256 !== "string" || !/^[0-9a-f]{64}$/.test(value.models_sha256) || !Array.isArray(value.controllers) || value.controllers.length !== 26) return false;
        let reported=0,census=true;
        for(let i=0;i<26;i++) {
            const row=value.controllers[i];
            if(!this.guiExact(row,["slot","serialized_class_uid","status","parameter_count","enumeration_status","parameters","serialized_name_count","matched_serialized_name_count"])
                || row.slot !== (i===25?"amp":"effect"+(i+1)) || typeof row.serialized_class_uid !== "string" || !/^[0-9A-F]{8}(?:-[0-9A-F]{4}){3}-[0-9A-F]{12}$/.test(row.serialized_class_uid)
                || !this.guiInteger(row.serialized_name_count,0,8192) || !this.guiInteger(row.matched_serialized_name_count,0,row.serialized_name_count))return false;
            if(row.status === "present") {if(!this.guiInteger(row.parameter_count,0,128))return false;reported+=row.parameter_count;}
            else {
                if(["node_absent","controller_absent","qi_failed","malformed_success","malformed_absence","identity_mismatch","negative_count","count_limit"].indexOf(row.status)<0
                    || row.parameter_count !== null || row.parameters !== null || row.enumeration_status !== "unavailable" || row.matched_serialized_name_count !== 0)return false;
                census=false;
            }
        }
        const budget=reported>256;let lists=census&&!budget,currents=true,coverage=true,enumerated=0;
        for(const row of value.controllers) {
            if(row.status !== "present")continue;
            if(budget) {if(row.parameters !== null || row.enumeration_status !== "descriptor_total_limit" || row.matched_serialized_name_count !== 0)return false;continue;}
            if(!Array.isArray(row.parameters) || row.parameters.length !== row.parameter_count)return false;
            let complete=true;const names=[];
            for(let i=0;i<row.parameters.length;i++) {
                const param=row.parameters[i];
                if(!this.guiExact(param,["index","status","description"]) || param.index !== i)return false;
                if(param.status === "observed") {const current=this.rumbleParametersDescription(param.description);if(current===null)return false;currents=currents&&current;enumerated++;if(names.indexOf(param.description.name)<0)names.push(param.description.name);}
                else {if(["parameter_absent","description_unavailable","unsupported_metadata"].indexOf(param.status)<0 || param.description !== null)return false;complete=false;}
            }
            if(row.enumeration_status !== (complete?"complete":"incomplete") || row.matched_serialized_name_count>names.length)return false;
            lists=lists&&complete;coverage=coverage&&row.matched_serialized_name_count===row.serialized_name_count;
        }
        return enumerated<=256 && value.reported_parameter_count===reported && value.enumerated_parameter_count===enumerated && value.descriptor_budget_exceeded===budget
            && value.census_complete===census && value.parameter_lists_complete===lists && value.access_metadata_complete===lists
            && value.current_values_complete===(lists&&currents) && value.serialized_name_coverage_complete===(lists&&coverage);
    }

    rumbleNamedParametersRequest(request) {
        return typeof request.expected_instance === "string" && request.expected_instance.length === 36
            && this.rumbleParametersRequest(Object.assign({},request,{operation:request.operation === "rumble_named_parameters_read" ? "rumble_parameters_read" : ""}));
    }

    rumbleNamedParametersFailure() {
        return {ok:false,outcome:"not_applied",native_outcome:"not_applied",mutation_capability:false,can_set_via_this_action:false,selection_authority:false,atomic_snapshot:false,audio_verified:false,persistence_verified:false,
            error:{code:"rumble_named_parameters_unavailable",message:"The bounded Rumble named-parameter observation was not established"}};
    }

    rumbleNamedParametersDescription(value) {
        const current=this.rumbleParametersDescription(value);
        if(current===null)return null;
        for(const key of ["current","min","max","default"]) {
            const number=value[key];
            if(number.status === "observed" && (number.kind === "integer" ? /[^0-9-]/.test(number.decimal) : number.bits_hex.length !== 16))return null;
        }
        if(value.normalized.status === "observed" && value.normalized.bits_hex.length !== 8)return null;
        return current;
    }

    rumbleNamedParametersResult(value,request) {
        const fields=["ok","outcome","operation","schema","instance","source","scope","controllers","models_sha256","before_after_model_ids_equal","before_after_name_sets_equal","name_set_complete","controller_counts_complete","named_metadata_complete","access_metadata_complete","current_values_complete","expected_name_count","matched_name_count","value_semantics","mutation_capability","can_set_via_this_action","selection_authority","atomic_snapshot","audio_verified","persistence_verified"];
        if (!this.guiExact(value,fields) || this.rumbleSerializationBytes(Object.assign({},value,{plugin:"Rumble Native",native_outcome:"observed"}))>262144
            || value.ok !== true || value.outcome !== "observed" || value.operation !== "rumble_named_parameters_read" || value.schema !== "rumble_named_parameters_v1"
            || value.source !== "component_alias_fixed_controllers" || value.scope !== "fixed_immediate_serialized_sibling_names"
            || value.before_after_model_ids_equal !== true || value.before_after_name_sets_equal !== true || value.name_set_complete !== true || value.value_semantics !== "sequential_snapshot"
            || ["mutation_capability","can_set_via_this_action","selection_authority","atomic_snapshot","audio_verified","persistence_verified"].some(k=>value[k]!==false)
            || !this.guiExact(value.instance,["object_uid","class_uid","native_class","object_id"]) || value.instance.object_uid !== request.expected_instance
            || value.instance.class_uid !== "B9D7536C-A010-457D-A182-36E5531164C9" || value.instance.native_class !== "AudioEffect" || value.instance.object_id !== "Rumble Native"
            || typeof value.models_sha256 !== "string" || value.models_sha256.length !== 64 || !/^[0-9a-f]{64}$/.test(value.models_sha256) || !Array.isArray(value.controllers) || value.controllers.length !== 26) return false;
        let expected=0,matched=0,counts=true,metadata=true,currents=true;
        for(let i=0;i<26;i++) {
            const row=value.controllers[i];
            if (!this.guiExact(row,["slot","serialized_class_uid","status","parameter_count","expected_names","parameters"])
                || row.slot !== (i===25?"amp":"effect"+(i+1)) || typeof row.serialized_class_uid !== "string" || row.serialized_class_uid.length !== 36 || !/^[0-9A-F]{8}(?:-[0-9A-F]{4}){3}-[0-9A-F]{12}$/.test(row.serialized_class_uid)
                || !Array.isArray(row.expected_names) || row.expected_names.length>64) return false;
            let previous="";
            for(const name of row.expected_names) {
                if(typeof name !== "string" || !/^[A-Za-z][A-Za-z0-9_]{0,63}$/.test(name) || /[^A-Za-z0-9_]/.test(name) || name<=previous)return false;
                previous=name;
            }
            expected+=row.expected_names.length;
            if(expected>256)return false;
            if(row.status !== "present") {
                if(["node_absent","controller_absent","qi_failed","malformed_success","malformed_absence","identity_mismatch","negative_count","count_limit"].indexOf(row.status)<0
                    || row.parameter_count !== null || row.parameters !== null)return false;
                counts=false;metadata=false;continue;
            }
            if(!this.guiInteger(row.parameter_count,0,128) || !Array.isArray(row.parameters) || row.parameters.length !== row.expected_names.length)return false;
            for(let j=0;j<row.parameters.length;j++) {
                const param=row.parameters[j],name=row.expected_names[j];
                if(!this.guiExact(param,["name","status","description"]) || param.name !== name)return false;
                if(param.status === "observed") {
                    const current=this.rumbleNamedParametersDescription(param.description);
                    if(current===null || param.description.name !== name)return false;
                    currents=currents&&current;matched++;
                } else {
                    if(["parameter_absent","description_unavailable","unsupported_metadata"].indexOf(param.status)<0 || param.description !== null)return false;
                    metadata=false;
                }
            }
        }
        return value.expected_name_count===expected && value.matched_name_count===matched && value.controller_counts_complete===counts
            && value.named_metadata_complete===metadata && value.access_metadata_complete===metadata && value.current_values_complete===(metadata&&currents);
    }

    processorStateProfile(operation) {
        if (operation === "rumble_state_read") return {
            plugin: "Rumble Native", classUid: "B9D7536C-A010-457D-A182-36E5531164C9",
            receipt: "rumble_model_state_read", schema: "rumble_processor_state_v1",
            code: "rumble_processor_state_unavailable", product: "Rumble",
        };
        if (operation === "mustang_state_read") return {
            plugin: "Mustang Native", classUid: "11B8AA91-9BED-4A7F-90F4-02C6A6C7AF34",
            receipt: "mustang_model_state_read", schema: "mustang_processor_state_v1",
            code: "mustang_processor_state_unavailable", product: "Mustang",
        };
        return null;
    }

    processorStateRequest(request) {
        return this.guiExact(request,["operation","expected_instance"]) && this.processorStateProfile(request.operation) !== null
            && typeof request.expected_instance === "string" && /^[0-9A-F]{8}(?:-[0-9A-F]{4}){3}-[0-9A-F]{12}$/.test(request.expected_instance)
            && request.expected_instance !== "00000000-0000-0000-0000-000000000000";
    }

    processorStateFailure(profile) {
        return {ok:false,outcome:"not_applied",native_outcome:"not_applied",native_access_metadata_verified:false,mutation_capability:false,audio_verified:false,persistence_verified:false,
            error:{code:profile.code,message:"The bounded "+profile.product+" processor-state observation was not established"}};
    }

    processorStateNumber(value) {
        if (!value || typeof value !== "object") return false;
        if (value.kind === "float64") return this.guiExact(value,["kind","bits_hex"]) && typeof value.bits_hex === "string" && /^[0-9a-f]{16}$/.test(value.bits_hex)
            && (parseInt(value.bits_hex.slice(0,3),16) & 2047) !== 2047;
        if (!this.guiExact(value,["kind","decimal"]) || typeof value.decimal !== "string") return false;
        if (value.kind === "unsigned_integer") return /^(0|[1-9][0-9]*)$/.test(value.decimal) && (value.decimal.length < 20 || value.decimal.length === 20 && value.decimal <= "18446744073709551615");
        if (value.kind === "signed_integer") { const digits=value.decimal.slice(1); return /^-[1-9][0-9]*$/.test(value.decimal) && (digits.length < 19 || digits.length === 19 && digits <= "9223372036854775808"); }
        return false;
    }

    processorStateResult(value,request) {
        const profile = this.processorStateProfile(request.operation);
        if (!profile) return false;
        const fields=["ok","outcome","operation","schema","serialization","instance","source","capture_sha256","capture_byte_count","scope","complete","processors","processor_count","numeric_setting_count","models_sha256","settings_sha256","numeric_encoding","value_semantics","native_access_metadata_verified","mutation_capability","audio_verified","persistence_verified"];
        if (!this.guiExact(value,fields) || this.rumbleSerializationBytes(Object.assign({},value,{plugin:profile.plugin,native_outcome:"observed"})) > 32768
            || value.ok !== true || value.outcome !== "observed" || value.operation !== profile.receipt || value.schema !== profile.schema
            || value.serialization !== "component_alias_IStorable" || value.source !== "component_alias" || value.scope !== "direct_serialized_processor_ids_and_numeric_settings"
            || value.complete !== true || value.processor_count !== 26 || value.numeric_encoding !== "json_parsed_u64_i64_f64_bits_v1" || value.value_semantics !== "sequential_snapshot"
            || ["native_access_metadata_verified","mutation_capability","audio_verified","persistence_verified"].some(k=>value[k] !== false)
            || !this.guiExact(value.instance,["object_uid","class_uid","native_class","object_id"]) || value.instance.object_uid !== request.expected_instance
            || value.instance.class_uid !== profile.classUid || value.instance.native_class !== "AudioEffect"
            || typeof value.instance.object_id !== "string" || value.instance.object_id.length === 0
            || ["capture_sha256","models_sha256","settings_sha256"].some(k=>typeof value[k] !== "string" || !/^[0-9a-f]{64}$/.test(value[k]))
            || !this.guiInteger(value.capture_byte_count,0,16777216) || !this.guiInteger(value.numeric_setting_count,0,256) || !Array.isArray(value.processors) || value.processors.length !== 26) return false;
        let count=0;
        for (let i=0;i<26;i++) {
            const p=value.processors[i],slot=i===25?"amp":"effect"+(i+1);
            if (!this.guiExact(p,["slot","class_uid","zero_guid","settings"]) || p.slot !== slot || typeof p.class_uid !== "string"
                || !/^[0-9A-F]{8}(?:-[0-9A-F]{4}){3}-[0-9A-F]{12}$/.test(p.class_uid) || p.zero_guid !== (p.class_uid === "00000000-0000-0000-0000-000000000000")
                || !Array.isArray(p.settings) || p.settings.length > 64) return false;
            let previous="";
            for (const item of p.settings) {
                if (!this.guiExact(item,["name","value"]) || typeof item.name !== "string" || !/^[A-Za-z][A-Za-z0-9_]{0,63}$/.test(item.name) || item.name <= previous || !this.processorStateNumber(item.value)) return false;
                previous=item.name;count++;
            }
        }
        return count === value.numeric_setting_count && count <= 256;
    }

    rumbleSerializationRequest(request) {
        return this.guiExact(request, ["operation", "expected_instance"]) && request.operation === "rumble_serialization_inspect"
            && typeof request.expected_instance === "string" && /^[0-9A-F]{8}(?:-[0-9A-F]{4}){3}-[0-9A-F]{12}$/.test(request.expected_instance)
            && request.expected_instance !== "00000000-0000-0000-0000-000000000000";
    }

    rumbleSerializationBytes(value) {
        const text = JSON.stringify(value); let bytes = 0;
        for (let i = 0; i < text.length; i++) { const c = text.charCodeAt(i); bytes += c < 128 ? 1 : c < 2048 ? 2 : c >= 55296 && c <= 56319 ? (++i, 4) : 3; }
        return bytes;
    }

    rumbleSerializationFailure() {
        return { ok: false, outcome: "not_applied", native_outcome: "not_applied", mutation_capability: false, model_identity_verified: false,
            audio_verified: false, persistence_verified: false, error: { code: "rumble_serialization_unavailable", message: "The bounded Rumble serialization observation was not established" } };
    }

    rumbleSerializationResult(value, request) {
        const fields = ["ok","outcome","operation","schema","serialization","instance","source","capture_sha256","capture_byte_count","format","parse_complete","reason","root_kind","counts","value_semantics","mutation_capability","model_identity_verified","audio_verified","persistence_verified"];
        if (!this.guiExact(value, fields) || this.rumbleSerializationBytes(Object.assign({}, value, {plugin:"Rumble Native",native_outcome:"observed"})) > 4096
            || value.ok !== true || value.outcome !== "observed" || value.operation !== "rumble_serialization_inspect"
            || value.schema !== "rumble_alias_serialization_summary_v1" || value.serialization !== "component_alias_IStorable" || value.source !== "component_alias"
            || value.value_semantics !== "sequential_snapshot" || ["mutation_capability","model_identity_verified","audio_verified","persistence_verified"].some(key => value[key] !== false)
            || !this.guiExact(value.instance,["object_uid","class_uid","native_class","object_id"]) || value.instance.object_uid !== request.expected_instance
            || value.instance.class_uid !== "B9D7536C-A010-457D-A182-36E5531164C9" || value.instance.native_class !== "AudioEffect" || value.instance.object_id !== "Rumble Native"
            || typeof value.capture_sha256 !== "string" || !/^[0-9a-f]{64}$/.test(value.capture_sha256) || !this.guiInteger(value.capture_byte_count,0,16777216)) return false;
        if (value.parse_complete === false) {
            const reasons = { utf8_json: ["syntax","duplicate_key","trailing_document","limit","invalid_utf8"], utf8_xml: ["syntax","duplicate_attribute","unsupported_xml","trailing_document","limit","invalid_utf8"],
                zip_signature_only: ["unsupported_container"], opaque: ["opaque","invalid_utf8","invalid_bom","limit"] };
            return value.root_kind === null && value.counts === null && Object.prototype.hasOwnProperty.call(reasons,value.format) && reasons[value.format].indexOf(value.reason) >= 0;
        }
        const roots = {utf8_json:["json_object","json_array","json_primitive"],utf8_xml:["audio_effect_preset","music_effect_preset","attributes","attribute","other_xml"]};
        if (value.parse_complete !== true || value.reason !== null || !Object.prototype.hasOwnProperty.call(roots,value.format) || roots[value.format].indexOf(value.root_kind) < 0) return false;
        const c = value.counts;
        if (!this.guiExact(c,["known_tags","other_tags","known_ids","classids_total","classids_valid_guid","classids_zero_guid","classids_invalid"])) return false;
        let units = 0;
        for (const pair of [["known_tags",4],["known_ids",30]]) {
            const items = c[pair[0]]; if (!Array.isArray(items) || items.length !== pair[1] || items.some(n => !this.guiInteger(n,0,8192))) return false;
            units += items.reduce((sum,n) => sum+n,0);
        }
        if (["other_tags","classids_total","classids_valid_guid","classids_zero_guid","classids_invalid"].some(key => !this.guiInteger(c[key],0,8192))) return false;
        const rootTag = ["audio_effect_preset","music_effect_preset","attributes","attribute"].indexOf(value.root_kind);
        if ((rootTag >= 0 && c.known_tags[rootTag] === 0) || (value.root_kind === "other_xml" && c.other_tags === 0)
            || (value.root_kind === "json_primitive" && units+c.other_tags+c.classids_total !== 0)) return false;
        return units+c.other_tags+c.classids_total <= 8192 && c.classids_total === c.classids_valid_guid+c.classids_invalid && c.classids_zero_guid <= c.classids_valid_guid
            && (value.format !== "utf8_json" || (c.other_tags === 0 && c.known_tags.every(n => n === 0)));
    }

    chorderChordsRequest(request) {
        return this.guiExact(request, ["operation", "expected_instance", "offset", "limit"])
            && request.operation === "chorder_chords_get" && typeof request.expected_instance === "string"
            && /^[0-9A-F]{8}(?:-[0-9A-F]{4}){3}-[0-9A-F]{12}$/.test(request.expected_instance)
            && request.expected_instance !== "00000000-0000-0000-0000-000000000000"
            && this.guiInteger(request.offset, 0, 127) && this.guiInteger(request.limit, 1, 16);
    }

    chorderChordsResult(result, request) {
        const fields = ["ok", "outcome", "operation", "scope", "schema", "serialization", "instance", "source", "total", "offset", "limit",
            "count", "next", "chords", "capture_sha256", "capture_byte_count", "model_sha256", "value_semantics", "mutation_capability",
            "persistence_verified", "audio_verified"];
        const count = Math.min(request.limit, 128 - request.offset), next = request.offset + count;
        if (!this.guiExact(result, fields) || result.ok !== true || result.outcome !== "observed"
            || result.operation !== "chorder_chords_get" || result.scope !== "component_alias_IStorable_chorder_chords"
            || result.schema !== "chorder_music_effect_preset_v1" || result.serialization !== "component_alias_IStorable"
            || result.source !== "component_alias" || result.total !== 128 || result.offset !== request.offset
            || result.limit !== request.limit || result.count !== count || result.next !== (next < 128 ? next : null)
            || result.value_semantics !== "sequential_snapshot" || result.mutation_capability !== false
            || result.persistence_verified !== false || result.audio_verified !== false
            || !this.guiExact(result.instance, ["object_uid", "class_uid", "native_class", "object_id"])
            || result.instance.object_uid !== request.expected_instance || result.instance.class_uid !== "D2D9B002-12FC-4F1D-AFDA-70336D1DC108"
            || ["native_class", "object_id"].some(key => typeof result.instance[key] !== "string" || result.instance[key].length > 512)
            || ["capture_sha256", "model_sha256"].some(key => typeof result[key] !== "string" || !/^[0-9a-f]{64}$/.test(result[key]))
            || !this.guiInteger(result.capture_byte_count, 1, 1048576) || !Array.isArray(result.chords) || result.chords.length !== count) return false;
        return result.chords.every((chord, index) => this.guiExact(chord, ["input_pitch", "output_pitches"])
            && chord.input_pitch === request.offset + index && Array.isArray(chord.output_pitches) && chord.output_pitches.length <= 128
            && chord.output_pitches.every((pitch, output) => this.guiInteger(pitch, 0, 127)
                && (output === 0 || chord.output_pitches[output - 1] < pitch)));
    }

    multiChildFilterEnvRequest(request) {
        const ids = ["expected_instance", "expected_child_slot", "expected_child_instance"];
        const fields = ["operation", "child_slot", "expected_float_bits", "float_bits", ...ids];
        if (!this.guiExact(request, fields) || request.operation !== "multi_child_filter_env_set"
            || !["Inst01", "Inst02"].includes(request.child_slot)
            || !ids.every(key => this.insertChainUid(request[key]))
            || new Set(ids.map(key => request[key])).size !== ids.length
            || request.expected_float_bits === request.float_bits) return false;
        return [request.expected_float_bits, request.float_bits].every(bits => {
            const value = this.guiBitsNumber(bits, 64);
            return value >= 0 && value <= 10000;
        });
    }

    multiChildFilterEnvResult(result, request) {
        if (result.ok === false) {
            return this.guiExact(result, ["ok", "outcome", "error"])
                && ["not_applied", "unknown"].includes(result.outcome)
                && this.guiExact(result.error, ["code", "message"])
                && typeof result.error.code === "string" && /^[a-z0-9_]{1,64}$/.test(result.error.code)
                && typeof result.error.message === "string" && result.error.message.length <= 512;
        }
        const matches = (instance, uid, cls) =>
            this.guiExact(instance, ["object_uid", "class_uid", "native_class", "object_id"])
            && instance.object_uid === uid && instance.class_uid === cls && instance.native_class === "AudioSynth"
            && typeof instance.object_id === "string";
        return this.guiExact(result, ["ok", "outcome", "operation", "source", "parameter", "instance",
            "child_slot", "child_slot_uid", "child_instance", "before_float_bits", "after_float_bits"])
            && result.ok === true && result.outcome === "applied_unverified" && result.operation === request.operation
            && result.source === "dsp" && result.parameter === "modulationTable.cell1.amount"
            && matches(result.instance, request.expected_instance, "B9D410AD-E47D-495E-8AEE-10D2B2987CC7")
            && result.child_slot === request.child_slot && result.child_slot_uid === request.expected_child_slot
            && matches(result.child_instance, request.expected_child_instance, "B625F134-4485-4A50-A3C8-C9CF0C5495E1")
            && result.before_float_bits === request.expected_float_bits && result.after_float_bits === request.float_bits;
    }

    chorderChordsFailure(error) {
        const valid = this.guiExact(error, ["code", "message"]) && typeof error.code === "string" && error.code.length > 0 && error.code.length <= 64
            && typeof error.message === "string" && error.message.length <= 512;
        return { ok: false, outcome: "not_applied", mutation_capability: false, persistence_verified: false, audio_verified: false,
            error: valid ? error : { code: "invalid_chorder_chords_read", message: "The stored Chorder model observation was not established" } };
    }

    guiBitsNumber(bits, width) {
        if (typeof bits !== "string" || !(width === 32 ? /^[0-9A-F]{8}$/ : /^[0-9A-F]{16}$/).test(bits)) return NaN;
        const high = parseInt(bits.slice(0, 8), 16);
        const exponent = width === 32 ? (high >>> 23) & 255 : (high >>> 20) & 2047;
        const mantissa = width === 32 ? high & 8388607 : (high & 1048575) * 4294967296 + parseInt(bits.slice(8), 16);
        const maxExponent = width === 32 ? 255 : 2047;
        if (exponent === maxExponent) return mantissa ? NaN : (high >>> 31 ? -Infinity : Infinity);
        const fractionBits = width === 32 ? 23 : 52;
        const bias = width === 32 ? 127 : 1023;
        const magnitude = exponent === 0 ? mantissa * Math.pow(2, 1 - bias - fractionBits)
            : (1 + mantissa / Math.pow(2, fractionBits)) * Math.pow(2, exponent - bias);
        return high >>> 31 ? -magnitude : magnitude;
    }

    guiNumberEqual(left, right) {
        return left === right && (left !== 0 || 1 / left === 1 / right);
    }

    guiTypedScalar(typed, scalar) {
        if (typed === null) return scalar === null;
        if (!this.guiExact(typed, ["variant_tag", "data"]) || !this.guiInteger(typed.variant_tag, -32768, 32767)) return false;
        const data = typed.data;
        if (!data || typeof data !== "object" || Array.isArray(data)) return false;
        const kind = typed.variant_tag & 15;
        if (data.kind === "integer" && kind === 1) {
            if (this.guiExact(data, ["kind", "value"]))
                return this.guiInteger(data.value, -9007199254740991, 9007199254740991) && scalar === data.value;
            if (!this.guiExact(data, ["kind", "exact_decimal"]) || scalar !== null || typeof data.exact_decimal !== "string"
                || !/^-?[1-9][0-9]{0,18}$/.test(data.exact_decimal)) return false;
            const negative = data.exact_decimal.charAt(0) === "-";
            const digits = negative ? data.exact_decimal.slice(1) : data.exact_decimal;
            return Math.abs(Number(data.exact_decimal)) > 9007199254740991
                && (digits.length < 19 || digits <= (negative ? "9223372036854775808" : "9223372036854775807"));
        }
        if (data.kind === "float" && kind === 2)
            return this.guiExact(data, ["kind", "value", "bits_hex"]) && typeof data.value === "number" && isFinite(data.value)
                && this.guiNumberEqual(data.value, this.guiBitsNumber(data.bits_hex, 64)) && this.guiNumberEqual(scalar, data.value);
        if (data.kind === "text" && kind === 3)
            return this.guiExact(data, ["kind", "value"]) && typeof data.value === "string" && data.value.length <= 4096 && scalar === data.value;
        if (scalar !== null) return false;
        if (data.kind === "empty" && kind === 0) return this.guiExact(data, ["kind"]);
        if (data.kind === "opaque_object" && kind === 4)
            return this.guiExact(data, ["kind", "present"]) && typeof data.present === "boolean";
        if (data.kind === "non_finite_float" && kind === 2)
            return this.guiExact(data, ["kind", "bits_hex"]) && typeof data.bits_hex === "string"
                && /^[0-9A-F]{16}$/.test(data.bits_hex) && !isFinite(this.guiBitsNumber(data.bits_hex, 64));
        return data.kind === "unsupported" && kind > 4 && this.guiExact(data, ["kind", "tag"]) && data.tag === kind;
    }

    guiDescription(value) {
        return this.guiFixedDescription(value, "autofill");
    }

    guiFixedDescription(value, name) {
        const fields = ["name", "title", "tag", "value", "text", "min", "max", "default", "normalized", "enabled", "readOnly", "writable",
            "native_kind", "native_value", "native_min", "native_max", "native_default", "native_normalized", "native_support", "support", "display_parser"];
        if (["autofill", "learnMode", "learnInputPitch", "learnChord", "chordAssigned"].indexOf(name) < 0
            || !this.guiExact(value, fields) || value.name !== name || value.title !== name
            || !this.guiInteger(value.tag, -2147483648, 2147483647)
            || (value.text !== null && (typeof value.text !== "string" || value.text.length > 4096))
            || ["enabled", "readOnly", "writable"].some(key => typeof value[key] !== "boolean")
            || typeof value.native_kind !== "string"
            || !/^(Toggle|Integer|Float|String|List|Command|Color|Image|Segments|Scroll|TextModel|Unknown\(-?[0-9]{1,10}\))$/.test(value.native_kind)
            || typeof value.display_parser !== "string" || value.display_parser.length > 96
            || !/^(Unsupported|LiteralString|PlainNumeric|NativeFormatter \{ flags: -?[0-9]{1,10} \})$/.test(value.display_parser)
            || !this.guiExact(value.native_support, ["raw_number", "normalized", "display_text"])
            || !this.guiExact(value.support, ["raw", "normalized", "text"])
            || Object.keys(value.native_support).some(key => typeof value.native_support[key] !== "boolean")
            || Object.keys(value.support).some(key => typeof value.support[key] !== "boolean")) return false;
        if ((!value.enabled || value.readOnly) && Object.keys(value.native_support).some(key => value.native_support[key])) return false;
        for (const pair of [["native_value", "value"], ["native_min", "min"], ["native_max", "max"], ["native_default", "default"]])
            if (!this.guiTypedScalar(value[pair[0]], value[pair[1]])) return false;
        const normalized = value.native_normalized;
        if (!normalized || typeof normalized !== "object" || Array.isArray(normalized)) return false;
        if (normalized.kind === "not_applicable") {
            if (!this.guiExact(normalized, ["kind"]) || value.normalized !== null) return false;
        } else if (["float32", "invalid_float32", "non_finite_float32"].indexOf(normalized.kind) >= 0) {
            if (!this.guiExact(normalized, ["kind", "bits_hex"]) || typeof normalized.bits_hex !== "string" || !/^[0-9A-F]{8}$/.test(normalized.bits_hex)) return false;
            const number = this.guiBitsNumber(normalized.bits_hex, 32);
            if (normalized.kind === "float32" ? !isFinite(number) || !this.guiNumberEqual(number, value.normalized)
                : isFinite(number) || value.normalized !== null) return false;
        } else return false;
        const safe = [value.native_value, value.native_min, value.native_max, value.native_default]
            .every(typed => !typed || typed.data.exact_decimal === undefined);
        if (value.support.raw !== (safe && value.native_support.raw_number)
            || value.support.normalized !== (safe && value.native_support.normalized)
            || value.support.text !== (safe && value.native_support.display_text)) return false;
        const opaque = value.native_value && ["opaque_object", "unsupported", "non_finite_float"].indexOf(value.native_value.data.kind) >= 0;
        return value.writable === (!!safe && !opaque && (value.native_support.raw_number || value.native_support.normalized || value.native_support.display_text));
    }

    guiToggleProfile(value) {
        return this.guiToggleProfileNamed(value, "autofill");
    }

    guiToggleProfileNamed(value, name) {
        return this.guiFixedDescription(value, name) && value.native_kind === "Toggle" && value.enabled === true && value.readOnly === false
            && value.writable === true && value.support.raw === true && (value.value === 0 || value.value === 1)
            && value.min === 0 && value.max === 1 && [value.native_value, value.native_min, value.native_max].every(typed => typed
                && [1, 2].indexOf(typed.variant_tag) >= 0 && typed.variant_tag === value.native_value.variant_tag
                && (typed.data.kind === "integer" || typed.data.kind === "float"
                    && typed.data.bits_hex === (typed.data.value === 1 ? "3FF0000000000000" : "0000000000000000")));
    }

    guiEditRequest(request) {
        return this.guiExact(request, ["operation", "enabled", "expected_instance"])
            && typeof request.enabled === "boolean" && this.insertChainUid(request.expected_instance);
    }

    guiEditResult(result, request) {
        if (result.ok === false) {
            const fields = ["ok", "outcome", "error"];
            if (result.edit_phase !== undefined) fields.push("edit_phase");
            if (result.instance !== undefined) fields.push("instance");
            return this.guiExact(result, fields) && ["not_applied", "unknown"].indexOf(result.outcome) >= 0
                && (result.edit_phase === undefined || this.numericEditPhase(result.edit_phase))
                && (result.outcome !== "not_applied" || result.edit_phase === undefined || result.edit_phase === "prepared")
                && this.guiExact(result.error, ["code", "message"]) && typeof result.error.code === "string"
                && /^[a-zA-Z0-9_]{1,64}$/.test(result.error.code) && typeof result.error.message === "string" && result.error.message.length <= 512;
        }
        const fields = ["ok", "outcome", "operation", "instance", "binding_source", "logical_parameter", "receiver", "requested_enabled",
            "edit_phase", "gui_parameter", "gui_value_verified", "verification_scope", "persistence_verified", "effects_verified", "dsp_propagation_verified"];
        if (!this.guiExact(result, fields) || result.ok !== true || result.outcome !== "applied_unverified"
            || result.operation !== "edit_chorder_autofill" || result.binding_source !== "dsp"
            || result.logical_parameter !== "chorder.autofill" || result.receiver !== "editor_control"
            || result.requested_enabled !== request.enabled || result.edit_phase !== "closed_checked"
            || !this.guiExact(result.gui_parameter, ["name", "before", "after"]) || result.gui_parameter.name !== "autofill"
            || !this.guiToggleProfile(result.gui_parameter.before) || !this.guiToggleProfile(result.gui_parameter.after)
            || typeof result.gui_value_verified !== "boolean" || result.verification_scope !== "gui_receiver_current_value"
            || result.persistence_verified !== false || result.effects_verified !== false || result.dsp_propagation_verified !== false)
            return false;
        const before = result.gui_parameter.before, after = result.gui_parameter.after;
        const mutable = ["value", "text", "normalized", "native_value", "native_normalized"];
        if (Object.keys(before).some(key => mutable.indexOf(key) < 0 && JSON.stringify(before[key]) !== JSON.stringify(after[key]))) return false;
        if (before.native_value.variant_tag !== after.native_value.variant_tag) return false;
        const desired = request.enabled ? 1 : 0;
        const exact = after.value === desired && (after.native_value.data.kind !== "float"
            || after.native_value.data.bits_hex === (request.enabled ? "3FF0000000000000" : "0000000000000000"));
        return result.gui_value_verified === exact;
    }

    guiLearningChange(change) {
        if (this.guiExact(change, ["kind", "enabled"]) && change.kind === "learn_mode") return typeof change.enabled === "boolean";
        if (this.guiExact(change, ["kind", "pitch"]) && change.kind === "input_pitch")
            return change.pitch === null || this.guiInteger(change.pitch, 0, 127);
        return this.guiExact(change, ["kind", "expected_input_pitch", "output_pitch", "enabled"]) && change.kind === "chord_note"
            && this.guiInteger(change.expected_input_pitch, 0, 127) && this.guiInteger(change.output_pitch, 0, 127)
            && typeof change.enabled === "boolean";
    }

    guiLearningRequest(request) {
        return this.insertChainUid(request.expected_instance)
            && (request.operation === "chorder_learning_get" ? this.guiExact(request, ["operation", "expected_instance"])
                : request.operation === "edit_chorder_model" && this.guiExact(request, ["operation", "expected_instance", "change"])
                    && this.guiLearningChange(request.change));
    }

    guiLearningInstance(instance) {
        return this.guiExact(instance, ["object_uid", "class_uid", "native_class", "object_id"])
            && this.insertChainUid(instance.object_uid) && instance.class_uid === "D2D9B002-12FC-4F1D-AFDA-70336D1DC108"
            && ["native_class", "object_id"].every(key => typeof instance[key] === "string" && instance[key].length <= 512);
    }

    guiLearningPitchProfile(value) {
        return this.guiFixedDescription(value, "learnInputPitch") && value.native_kind === "Integer" && value.tag === 6
            && value.enabled === true && value.readOnly === false && value.writable === true && value.support.raw === true
            && this.guiInteger(value.value, -1, 127) && value.min === -1 && value.max === 127 && value.default === -1
            && [value.native_value, value.native_min, value.native_max, value.native_default].every(typed => typed
                && typed.variant_tag === 1 && typed.data.kind === "integer" && this.guiExact(typed.data, ["kind", "value"]));
    }

    guiLearningMemberProfile(value) {
        return this.guiToggleProfileNamed(value, "learnChord") && value.tag === 1 && value.default === 0
            && [value.native_value, value.native_min, value.native_max, value.native_default].every(typed => typed
                && typed.variant_tag === 1 && typed.data.kind === "integer" && this.guiExact(typed.data, ["kind", "value"]));
    }

    guiLearningResult(result, request) {
        const setter = request.operation === "edit_chorder_model";
        const note = setter && request.change.kind === "chord_note";
        if (result.ok === false) {
            const fields = ["ok", "outcome", "error"];
            if (result.instance !== undefined) fields.push("instance");
            if (result.edit_phase !== undefined) fields.push("edit_phase");
            return this.guiExact(result, fields) && (result.outcome === "not_applied" || setter && result.outcome === "unknown")
                && (result.instance === undefined || this.guiLearningInstance(result.instance) && result.instance.object_uid === request.expected_instance)
                && (result.edit_phase === undefined || this.numericEditPhase(result.edit_phase))
                && (result.outcome !== "not_applied" || result.edit_phase === undefined || result.edit_phase === "prepared")
                && this.guiExact(result.error, ["code", "message"]) && typeof result.error.code === "string"
                && /^[a-zA-Z0-9_]{1,64}$/.test(result.error.code) && typeof result.error.message === "string" && result.error.message.length <= 512;
        }
        if (!this.guiLearningInstance(result.instance) || result.ok !== true || result.receiver !== "editor_controller"
            || result.storage_semantics !== (note ? "selected_chord_membership_gui_current_value" : "transient_learning_controls")) return false;
        if (!setter) return this.guiExact(result, ["ok", "outcome", "operation", "instance", "receiver", "mutation_capability",
            "value_semantics", "binding", "coverage", "parameters", "storage_semantics"])
            && result.outcome === "observed" && result.operation === "chorder_learning_get" && result.mutation_capability === false
            && result.value_semantics === "sequential_snapshot"
            && this.guiExact(result.binding, ["editor_match", "autofill_same_gui", "controller_same_observer"])
            && result.binding.editor_match === "canonical_iunknown" && result.binding.autofill_same_gui === true
            && result.binding.controller_same_observer === true
            && this.guiExact(result.coverage, ["complete", "candidate_count", "visited_views", "max_views", "max_depth"])
            && result.coverage.complete === true && result.coverage.candidate_count === 1 && result.coverage.max_views === 256
            && result.coverage.max_depth === 32 && this.guiInteger(result.coverage.visited_views, 1, 256)
            && this.guiExact(result.parameters, ["learnMode", "learnInputPitch"])
            && this.guiFixedDescription(result.parameters.learnMode, "learnMode")
            && this.guiFixedDescription(result.parameters.learnInputPitch, "learnInputPitch");
        const mode = request.change.kind === "learn_mode", name = note ? "learnChord" : mode ? "learnMode" : "learnInputPitch";
        const fields = ["ok", "outcome", "operation", "instance", "binding_source", "receiver", "requested_change",
            "edit_phase", "gui_parameter", "gui_value_verified", "verification_scope", "persistence_verified", "effects_verified",
            "dsp_propagation_verified", "storage_semantics"];
        if (note) fields.push("stored_model_verified", "output_pitch_mapping", "selection_semantics");
        if (!this.guiExact(result, fields) || result.outcome !== "applied_unverified"
            || result.operation !== "edit_chorder_model" || result.binding_source !== "dsp" || result.edit_phase !== "closed_checked"
            || !this.guiLearningChange(result.requested_change)
            || result.requested_change.kind !== request.change.kind
            || (note ? result.requested_change.enabled !== request.change.enabled
                || result.requested_change.expected_input_pitch !== request.change.expected_input_pitch
                || result.requested_change.output_pitch !== request.change.output_pitch
                : mode ? result.requested_change.enabled !== request.change.enabled : result.requested_change.pitch !== request.change.pitch)
            || note && (result.stored_model_verified !== false || result.output_pitch_mapping !== "source_declared_unverified"
                || result.selection_semantics !== "synchronous_guarded_comparison_not_atomic_snapshot")
            || !this.guiExact(result.gui_parameter, ["name", "before", "after"]) || result.gui_parameter.name !== name
            || typeof result.gui_value_verified !== "boolean" || result.verification_scope !== "gui_receiver_current_value"
            || result.persistence_verified !== false || result.effects_verified !== false || result.dsp_propagation_verified !== false) return false;
        const before = result.gui_parameter.before, after = result.gui_parameter.after;
        if (note ? !this.guiLearningMemberProfile(before) || !this.guiLearningMemberProfile(after)
            : mode ? !this.guiToggleProfileNamed(before, name) || !this.guiToggleProfileNamed(after, name)
                : !this.guiLearningPitchProfile(before) || !this.guiLearningPitchProfile(after)) return false;
        const mutable = ["value", "text", "normalized", "native_value", "native_normalized"];
        if (Object.keys(before).some(key => mutable.indexOf(key) < 0 && JSON.stringify(before[key]) !== JSON.stringify(after[key]))
            || before.native_value.variant_tag !== after.native_value.variant_tag) return false;
        const desired = note || mode ? (request.change.enabled ? 1 : 0) : (request.change.pitch === null ? -1 : request.change.pitch);
        return result.gui_value_verified === (after.value === desired);
    }

    guiLearningFailure(error, setter, dispatched, parsed) {
        const result = { ok: false, outcome: setter && dispatched ? "unknown" : "not_applied",
            error: { code: "native_chorder_learning_failed", message: String(error).slice(0, 512) } };
        if (setter && parsed && this.numericEditPhase(parsed.edit_phase)) result.edit_phase = parsed.edit_phase;
        return result;
    }

    guiComparisonRequest(request) {
        return Object.keys(request).every(key => ["operation", "source", "param", "expected_instance", "compare_gui", "include_owner"].indexOf(key) >= 0)
            && request.compare_gui === true && request.source === "dsp" && request.param === "chorder.autofill"
            && this.insertChainUid(request.expected_instance)
            && (request.include_owner === undefined || typeof request.include_owner === "boolean");
    }

    guiObserverMetadata(value) {
        if (this.guiExact(value, ["status"]) && value.status === "absent") return true;
        if (!this.guiExact(value, ["status", "report"]) || value.status !== "observed") return false;
        const report = value.report;
        const text = value => typeof value === "string" && value.length <= 512;
        const optionalText = value => value === null || text(value);
        const optionalUid = value => value === null || this.insertChainUid(value);
        if (!this.guiExact(report, ["coverage", "scope", "mutation_capability", "complete", "limits", "nodes", "edges", "diagnostics"])
            || report.coverage !== "bounded_parameter_controller_metadata" || report.scope !== "parameter_controller_observation"
            || report.mutation_capability !== false || typeof report.complete !== "boolean"
            || !this.guiExact(report.limits, ["nodes", "depth", "ancestors", "children_per_node"])
            || report.limits.nodes !== 1 || report.limits.depth !== 0 || report.limits.ancestors !== 0 || report.limits.children_per_node !== 1
            || !Array.isArray(report.nodes) || report.nodes.length !== 1 || !Array.isArray(report.edges) || report.edges.length !== 0
            || !Array.isArray(report.diagnostics) || report.diagnostics.length > 3) return false;
        const node = report.nodes[0];
        if (!this.guiExact(node, ["index", "identity", "child_count", "declared_interfaces", "reflection"]) || node.index !== 0
            || (node.child_count !== null && !this.guiInteger(node.child_count, 0, 1000000))) return false;
        if (node.identity !== null && (!this.guiExact(node.identity, ["id", "object_uid", "class_uid"])
            || !text(node.identity.id) || !optionalUid(node.identity.object_uid) || !optionalUid(node.identity.class_uid))) return false;
        if ((node.identity === null) !== (node.child_count === null)) return false;
        if (node.declared_interfaces !== null && (!this.guiExact(node.declared_interfaces, ["preset_collector", "preset_mediator", "storable"])
            || Object.keys(node.declared_interfaces).some(key => typeof node.declared_interfaces[key] !== "boolean"))) return false;
        const reflection = node.reflection;
        const issues = ["no_object_interface", "type_cycle", "type_depth_limit", "type_limit", "method_limit", "property_limit"];
        if (!this.guiExact(reflection, ["available", "types", "issues"]) || typeof reflection.available !== "boolean"
            || !Array.isArray(reflection.types) || reflection.types.length > 16 || !Array.isArray(reflection.issues)
            || reflection.issues.length > 34 || reflection.issues.some(issue => issues.indexOf(issue) < 0)
            || (!reflection.available && (reflection.types.length !== 0 || reflection.issues.length !== 1 || reflection.issues[0] !== "no_object_interface"))
            || (reflection.available && (reflection.types.length === 0 || reflection.issues.indexOf("no_object_interface") >= 0))) return false;
        let methods = 0, properties = 0;
        for (const info of reflection.types) {
            if (!this.guiExact(info, ["name", "namespace", "class_uid", "flags", "methods", "properties"])
                || !text(info.name) || !optionalText(info.namespace) || !optionalUid(info.class_uid)
                || !this.guiInteger(info.flags, -2147483648, 2147483647) || !Array.isArray(info.methods) || !Array.isArray(info.properties)) return false;
            methods += info.methods.length;
            properties += info.properties.length;
            if (methods > 256 || properties > 256
                || info.methods.some(method => !this.guiExact(method, ["name", "arguments", "return_type"])
                    || !text(method.name) || !optionalText(method.arguments) || !optionalText(method.return_type))
                || info.properties.some(property => !this.guiExact(property, ["name", "data_type", "type_name", "has_type_info"])
                    || !text(property.name) || !this.guiInteger(property.data_type, -2147483648, 2147483647)
                    || !optionalText(property.type_name) || typeof property.has_type_info !== "boolean")) return false;
        }
        const seen = [];
        for (const diagnostic of report.diagnostics) {
            if (!diagnostic || ["ancestor_limit", "child_limit", "depth_limit"].indexOf(diagnostic.kind) < 0
                || seen.indexOf(diagnostic.kind) >= 0
                || !this.guiExact(diagnostic, diagnostic.kind === "ancestor_limit" ? ["kind"] : ["kind", "node"])
                || (diagnostic.kind !== "ancestor_limit" && diagnostic.node !== 0)) return false;
            seen.push(diagnostic.kind);
        }
        return report.complete === (report.diagnostics.length === 0 && reflection.issues.length === 0);
    }

    guiInterfaceQuery(query) {
        return query && query.status === "failed"
            ? this.guiExact(query, ["status", "query_status"]) && this.guiInteger(query.query_status, -2147483648, 2147483647)
            : this.guiExact(query, ["status"]) && ["not_attempted", "unsupported", "present"].indexOf(query.status) >= 0;
    }

    guiLearningChild(probe, owner) {
        const common = ["status", "scope", "child_id", "mutation_capability", "value_semantics", "output_pitch_mapping",
            "interfaces", "root_child_count"];
        const observed = probe && probe.status === "observed";
        if (!this.guiExact(probe, common.concat(observed ? ["binding", "parameters"] : ["reason"]))
            || probe.scope !== "fixed_chorder_pitch61_learning_parameters" || probe.child_id !== "pitch61"
            || probe.mutation_capability !== false || probe.value_semantics !== "sequential_snapshot"
            || probe.output_pitch_mapping !== "not_established"
            || !this.guiExact(probe.interfaces, ["root_node", "controller"])
            || !this.guiInterfaceQuery(probe.interfaces.root_node) || !this.guiInterfaceQuery(probe.interfaces.controller)
            || probe.root_child_count !== null && !this.guiInteger(probe.root_child_count, 0, 1000000)) return false;
        const direct = owner.status === "observed" && owner.binding && owner.binding.route === "direct"
            && owner.binding.autofill_same_gui === true && owner.binding.controller_same_observer === true
            && owner.interfaces.controller.status === "present" && owner.interfaces.provider.status === "unsupported"
            && owner.anchors.controller === "same_parameter" && owner.anchors.provider === "controller_absent";
        const root = probe.interfaces.root_node.status, controller = probe.interfaces.controller.status;
        if (!observed && probe.status === "unresolved" && probe.reason === "root_not_direct")
            return !direct && root === "not_attempted" && controller === "not_attempted" && probe.root_child_count === null;
        if (!direct) return false;
        if (!observed) {
            if (probe.status !== "unresolved") return false;
            if (probe.reason === "root_node_unsupported")
                return root === "unsupported" && controller === "not_attempted" && probe.root_child_count === null;
            if (probe.reason === "interface_query_failed")
                return root === "failed" && controller === "not_attempted" && probe.root_child_count === null
                    || root === "present" && controller === "failed" && probe.root_child_count === 128;
            if (root !== "present") return false;
            if (probe.reason === "root_shape_changed")
                return controller === "not_attempted" && probe.root_child_count !== null && probe.root_child_count !== 128;
            if (probe.root_child_count !== 128) return false;
            if (["child_absent", "child_id_mismatch", "child_detached"].indexOf(probe.reason) >= 0)
                return controller === "not_attempted";
            if (probe.reason === "controller_unsupported") return controller === "unsupported";
            return ["controller_identity_mismatch", "parameter_missing"].indexOf(probe.reason) >= 0 && controller === "present";
        }
        return root === "present" && controller === "present" && probe.root_child_count === 128
            && this.guiExact(probe.binding, ["root_same_observer", "parent_same_root", "controller_same_child"])
            && Object.keys(probe.binding).every(key => probe.binding[key] === true)
            && this.guiExact(probe.parameters, ["learnChord", "chordAssigned"])
            && this.guiFixedDescription(probe.parameters.learnChord, "learnChord")
            && this.guiFixedDescription(probe.parameters.chordAssigned, "chordAssigned");
    }

    guiControllerProbe(probe) {
        const common = ["status", "scope", "mutation_capability", "value_semantics", "interfaces", "anchors", "observer_metadata"];
        const hasChild = probe && Object.prototype.hasOwnProperty.call(probe, "learning_child");
        if (hasChild) common.push("learning_child");
        const observed = probe && probe.status === "observed";
        if (!this.guiExact(probe, common.concat(observed ? ["binding", "parameters"] : ["reason"]))
            || probe.scope !== "fixed_gui_declared_observer_controller" || probe.mutation_capability !== false
            || probe.value_semantics !== "sequential_snapshot" || !this.guiExact(probe.interfaces, ["controller", "provider"])
            || !this.guiExact(probe.anchors, ["controller", "provider"]) || !this.guiObserverMetadata(probe.observer_metadata)
            || hasChild && !this.guiLearningChild(probe.learning_child, probe)) return false;
        const anchors = ["not_attempted", "controller_absent", "parameter_absent", "identity_mismatch", "same_parameter"];
        const stable = ["controller_absent", "parameter_absent", "identity_mismatch"];
        for (const route of ["controller", "provider"]) {
            const query = probe.interfaces[route], anchor = probe.anchors[route];
            if (!this.guiInterfaceQuery(query) || anchors.indexOf(anchor) < 0) return false;
            if ((["not_attempted", "failed"].indexOf(query.status) >= 0 && anchor !== "not_attempted")
                || (query.status === "unsupported" && anchor !== "controller_absent")
                || (query.status === "present" && (anchor === "not_attempted" || route === "controller" && anchor === "controller_absent"))) return false;
        }
        const controller = probe.interfaces.controller.status, provider = probe.interfaces.provider.status;
        const left = probe.anchors.controller, right = probe.anchors.provider;
        if (!observed && probe.status === "unresolved" && probe.reason === "observer_absent")
            return controller === "not_attempted" && provider === "not_attempted" && probe.observer_metadata.status === "absent";
        if (probe.observer_metadata.status !== "observed" || controller === "not_attempted" || provider === "not_attempted") return false;
        const failed = controller === "failed" || provider === "failed";
        if (!observed) {
            if (probe.status !== "unresolved") return false;
            if (probe.reason === "interface_query_failed") return failed;
            if (failed) return false;
            if (probe.reason === "no_anchored_controller") return left !== "same_parameter" && right !== "same_parameter";
            if (probe.reason === "ambiguous_controller_routes") return left === "same_parameter" && right === "same_parameter";
            return probe.reason === "parameter_missing" && (left === "same_parameter" || right === "same_parameter");
        }
        if (failed || !this.guiExact(probe.binding, ["route", "autofill_same_gui", "controller_same_observer", "controller_same_direct_dsp"])
            || probe.binding.autofill_same_gui !== true || typeof probe.binding.controller_same_observer !== "boolean"
            || typeof probe.binding.controller_same_direct_dsp !== "boolean"
            || !this.guiExact(probe.parameters, ["learnMode", "learnInputPitch"])
            || !this.guiFixedDescription(probe.parameters.learnMode, "learnMode")
            || !this.guiFixedDescription(probe.parameters.learnInputPitch, "learnInputPitch")) return false;
        return probe.binding.route === "direct" && left === "same_parameter" && stable.indexOf(right) >= 0
            || probe.binding.route === "provider" && right === "same_parameter" && stable.indexOf(left) >= 0
            || probe.binding.route === "both" && left === "same_parameter" && right === "same_parameter";
    }

    guiComparisonReport(report, includeOwner) {
        const object = value => value && typeof value === "object" && !Array.isArray(value);
        const exact = (value, fields) => object(value) && Object.keys(value).length === fields.length
            && fields.every(key => Object.prototype.hasOwnProperty.call(value, key));
        const integer = (value, min, max) => typeof value === "number" && isFinite(value)
            && Math.floor(value) === value && value >= min && value <= max;
        const common = ["status", "scope", "parameter_name", "semantic_binding", "mutation_capability", "coverage"];
        if (!object(report) || report.scope !== "exact_device_named_control_candidate"
            || report.parameter_name !== "chorder.autofill" || report.semantic_binding !== "named_candidate_only"
            || report.mutation_capability !== false
            || !exact(report.coverage, ["complete", "candidate_count", "visited_views", "max_views", "max_depth"])
            || typeof report.coverage.complete !== "boolean" || report.coverage.max_views !== 128 || report.coverage.max_depth !== 32
            || !integer(report.coverage.visited_views, 0, 128) || !integer(report.coverage.candidate_count, 0, report.coverage.visited_views))
            return false;
        if (report.status === "unresolved") {
            const fields = common.concat(["reason"]);
            if (Object.prototype.hasOwnProperty.call(report, "walk_failure")) {
                fields.push("walk_failure");
                const failure = report.walk_failure;
                const stages = ["root", "control_query", "parameter_metadata", "control_identity", "children", "iterator",
                    "child_query", "view_identity", "edge", "cleanup", "context"];
                if (report.reason !== "incomplete_walk" || report.coverage.complete !== false
                    || !exact(failure, ["kind", "stage", "depth", "query_status"])
                    || stages.indexOf(failure.stage) < 0 || !integer(failure.depth, 0, 32)) return false;
                if (failure.stage === "control_query" && report.coverage.visited_views <= failure.depth) return false;
                const query = ["interface_query_failed", "missing_interface"].indexOf(failure.kind) >= 0;
                if (query) {
                    if (["root", "control_query", "control_identity", "child_query", "view_identity"].indexOf(failure.stage) < 0
                        || !integer(failure.query_status, -2147483648, 2147483647)
                        || (failure.kind === "missing_interface" && failure.query_status !== -2147467262)) return false;
                } else if (failure.query_status !== null) return false;
                const valid = query || (failure.kind === "context_guard_failed" || failure.kind === "inspection_failed")
                    || (failure.kind === "view_limit" && failure.stage === "children" && report.coverage.visited_views === 128)
                    || (failure.kind === "depth_limit" && failure.stage === "children" && failure.depth === 32
                        && report.coverage.visited_views >= 33)
                    || (failure.kind === "repeated_view" && failure.stage === "view_identity" && report.coverage.visited_views >= 2)
                    || (failure.kind === "detached_view" && failure.stage === "edge" && report.coverage.visited_views >= 2)
                    || (failure.kind === "missing_iterator" && failure.stage === "iterator")
                    || (failure.kind === "missing_view" && (failure.stage === "root" || failure.stage === "iterator"))
                    || (failure.kind === "parameter_metadata" && failure.stage === "parameter_metadata");
                if (!valid) return false;
            }
            return exact(report, fields)
                && ["missing_editor", "ambiguous_editor", "missing_root_interface", "incomplete_walk", "no_exact_named_control",
                    "ambiguous_named_controls", "stale_association", "deadline", "inspection_failed"].indexOf(report.reason) >= 0;
        }
        const compared = common.concat(["topParameterSame", "declaredObserverSame", "declaredObserverPresence", "originalSame",
            "originalBasis", "originalUnknownReason", "editorMatch", "gui_parameter"]);
        if (includeOwner === true) compared.push("controller_probe");
        return report.status === "compared" && exact(report, compared)
            && (includeOwner !== true || this.guiControllerProbe(report.controller_probe))
            && this.guiDescription(report.gui_parameter)
            && report.coverage.complete === true && report.coverage.candidate_count === 1
            && typeof report.topParameterSame === "boolean"
            && ["both_present", "both_absent", "one_absent"].indexOf(report.declaredObserverPresence) >= 0
            && (report.declaredObserverPresence === "both_present" ? typeof report.declaredObserverSame === "boolean" : report.declaredObserverSame === null)
            && report.originalSame === null && report.originalBasis === "not_compared" && report.originalUnknownReason === "not_observed"
            && ["canonical_iunknown", "stable_node_uid"].indexOf(report.editorMatch) >= 0;
    }

    guiComparisonFailure(message, report) {
        const gui = report && report.status === "unresolved" && this.guiComparisonReport(report) ? report : {
            status: "unresolved", scope: "exact_device_named_control_candidate", parameter_name: "chorder.autofill",
            semantic_binding: "named_candidate_only", mutation_capability: false, reason: "inspection_failed",
            coverage: { complete: false, candidate_count: 0, visited_views: 0, max_views: 128, max_depth: 32 }
        };
        return { ok: false, outcome: "not_applied", native_outcome: "not_applied", mutation_capability: false,
            error: { code: "native_gui_comparison_failed", message: String(message).slice(0, 512) }, gui_comparison: gui };
    }

    modelRequest(request) {
        const fields = ["operation", "catalog", "offset", "limit", "expected_instance"];
        const integer = (value, min, max) => typeof value === "number" && isFinite(value) && Math.floor(value) === value && value >= min && value <= max;
        return Object.keys(request).every(key => fields.indexOf(key) >= 0)
            && (request.catalog === "categories" || request.catalog === "effects")
            && integer(request.offset, 0, 4096) && integer(request.limit, 1, 32)
            && typeof request.expected_instance === "string"
            && /^[0-9A-F]{8}-[0-9A-F]{4}-[0-9A-F]{4}-[0-9A-F]{4}-[0-9A-F]{12}$/.test(request.expected_instance)
            && request.expected_instance !== "00000000-0000-0000-0000-000000000000";
    }

    modelResult(result, request) {
        const fields = ["ok", "outcome", "catalog", "model_name", "count", "offset", "rows", "next_offset", "complete",
            "all_flat_rows_observed", "atomic_snapshot", "mutation_capability", "scope", "instance"];
        const integer = (value, min, max) => typeof value === "number" && isFinite(value) && Math.floor(value) === value && value >= min && value <= max;
        if (Object.keys(result).some(key => fields.indexOf(key) < 0)
            || result.outcome !== "observed" || result.catalog !== request.catalog
            || result.model_name !== (request.catalog === "categories" ? "categoryModel" : "effectListModel")
            || !integer(result.count, 0, 4096) || result.offset !== request.offset || result.offset > result.count
            || !Array.isArray(result.rows) || result.rows.length !== Math.min(request.limit, result.count - result.offset)
            || result.scope !== "current_selector_flat_model" || result.atomic_snapshot !== false || result.mutation_capability !== false
            || !result.instance || result.instance.object_uid !== request.expected_instance
            || ["11B8AA91-9BED-4A7F-90F4-02C6A6C7AF34", "B9D7536C-A010-457D-A182-36E5531164C9"].indexOf(result.instance.class_uid) < 0)
            return false;
        let units = 0;
        for (let i = 0; i < result.rows.length; i++) {
            const row = result.rows[i];
            if (!row || typeof row !== "object" || Array.isArray(row)
                || Object.keys(row).some(key => ["index", "title", "title_available"].indexOf(key) < 0)
                || row.index !== result.offset + i || typeof row.title !== "string" || row.title.length > 512
                || typeof row.title_available !== "boolean") return false;
            units += row.title.length;
        }
        const end = result.offset + result.rows.length;
        const complete = result.rows.every(row => row.title_available);
        return units <= 16384 && result.next_offset === (end < result.count ? end : null)
            && typeof result.complete === "boolean" && result.complete === complete
            && typeof result.all_flat_rows_observed === "boolean"
            && result.all_flat_rows_observed === (complete && result.offset === 0 && end === result.count);
    }

    insertChainUid(value) {
        return typeof value === "string" && /^[0-9A-F]{8}-[0-9A-F]{4}-[0-9A-F]{4}-[0-9A-F]{4}-[0-9A-F]{12}$/.test(value)
            && value !== "00000000-0000-0000-0000-000000000000";
    }

    insertGraphNodeFields(operation, value) {
        if (operation === "insert_slot_move") return ["source_node", "after_node", "following_node"];
        if (operation === "insert_slot_remove")
            return ["preceding_slot_node", "removed_slot_node", "following_slot_node", "expected_removed_instance"];
        if (operation === "insert_splitter_add") return ["after_node", "following_node"];
        if (operation === "insert_splitter_remove") {
            const fields = ["splitter_node", "merger_node", "first_slot_node", "second_slot_node"];
            for (const field of ["first_branch_tail_node", "second_branch_tail_node"]) {
                if (value && Object.prototype.hasOwnProperty.call(value, field)) fields.push(field);
            }
            return fields;
        }
        if (operation === "insert_splitter_remove_empty_nested")
            return ["splitter_node", "merger_node", "predecessor_slot_node", "successor_merger_node"];
        if (operation === "insert_splitter_remove_one_lane_nested")
            return ["splitter_node", "merger_node", "predecessor_slot_node", "successor_merger_node", "occupied_slot_node"];
        return null;
    }

    insertGraphBranchFields(operation, value) {
        const key = operation === "insert_slot_move" ? "branch"
            : operation === "insert_splitter_remove" ? "branch_continuations" : null;
        return key && value && Object.prototype.hasOwnProperty.call(value, key) ? [key] : [];
    }

    insertGraphEditRequest(request) {
        const nodes = request && this.insertGraphNodeFields(request.operation, request);
        if (!nodes) return false;
        const ids = ["expected_instance", "expected_graph"].concat(nodes);
        const branch = this.insertGraphBranchFields(request.operation, request);
        if (!this.guiExact(request, ["operation"].concat(ids, branch))
            || !ids.every(key => this.insertChainUid(request[key]))) return false;
        const nodeIds = nodes.map(key => request[key]);
        if (request.operation === "insert_slot_remove" && request.expected_removed_instance === request.expected_instance)
            return false;
        if (branch[0] === "branch" && !this.guiInteger(request.branch, 0, 1)) return false;
        if (branch[0] === "branch_continuations") {
            const ordered = request.branch_continuations;
            if (request.first_branch_tail_node !== undefined || request.second_branch_tail_node !== undefined
                || !Array.isArray(ordered) || ordered.length !== 2
                || !Array.isArray(ordered[0]) || !Array.isArray(ordered[1])) return false;
            const [first, second] = ordered;
            if (!((first.length === 2 && second.length === 0) || (first.length === 0 && second.length === 2)))
                return false;
            const continuationIds = [...first, ...second];
            if (!continuationIds.every(id => this.insertChainUid(id))) return false;
            nodeIds.push(...continuationIds);
        }
        return new Set(nodeIds).size === nodeIds.length;
    }

    insertGraphEditResult(result, request) {
        if (!result.ok) {
            return ["not_applied", "unknown"].includes(result.outcome)
                && this.guiExact(result.error, ["code", "message"])
                && typeof result.error.code === "string" && typeof result.error.message === "string"
                && result.error.code.length <= 64 && result.error.message.length <= 512;
        }
        const fields = ["expected_instance", "expected_graph"].concat(this.insertGraphNodeFields(request.operation, request),
            this.insertGraphBranchFields(request.operation, request));
        return this.guiExact(result, ["ok", "outcome", "operation", "verified", "instance"].concat(fields))
            && result.operation === request.operation && result.outcome === "applied_unverified"
            && result.verified === false && fields.every(key => key === "branch_continuations"
                ? JSON.stringify(result[key]) === JSON.stringify(request[key])
                : result[key] === request[key]);
    }

    insertChainArguments(args) {
        return args && typeof args === "object" && !Array.isArray(args)
            && Object.keys(args).every(key => ["channel", "action", "token", "expected_folder", "include_routing"].indexOf(key) >= 0)
            && typeof args.channel === "string" && !!args.channel.trim() && args.channel.length <= 256
            && !/[\x00-\x1f\x7f-\x9f]/.test(args.channel)
            && ["capture", "restore", "release"].indexOf(args.action) >= 0
            && (args.action === "capture" ? !Object.prototype.hasOwnProperty.call(args, "token")
                : typeof args.token === "string" && /^[0-9A-F]{64}$/.test(args.token))
            && (args.expected_folder === undefined || this.insertChainUid(args.expected_folder))
            && (args.include_routing === undefined
                || (args.action === "capture" && typeof args.include_routing === "boolean"));
    }

    insertChainResult(result, args) {
        const exact = (value, fields) => value && typeof value === "object" && !Array.isArray(value)
            && Object.keys(value).length === fields.length && fields.every(key => Object.prototype.hasOwnProperty.call(value, key));
        const integer = (value, min, max) => typeof value === "number" && isFinite(value)
            && Math.floor(value) === value && value >= min && value <= max;
        if (!result.ok)
            return exact(result, ["ok", "outcome", "error"]) && result.ok === false
                && ["not_applied", "unknown"].indexOf(result.outcome) >= 0
                && exact(result.error, ["code", "message"]) && typeof result.error.code === "string"
                && /^[a-zA-Z0-9_]{1,64}$/.test(result.error.code)
                && typeof result.error.message === "string" && result.error.message.length <= 512;
        const common = ["ok", "outcome", "scope", "format", "version", "folder", "verified", "effects_verified", "atomic_snapshot", "token"];
        const fields = args.action === "release" ? ["released"] : ["byte_count", "sha256", "part_count"];
        if (args.action === "restore") fields.push("load_accepted");
        if (args.include_routing === true) {
            const routing = result.routing;
            if (!routing || typeof routing !== "object") return false;
            if (routing.status === "observed") {
                const uid = value => typeof value === "string" && value === value.toLowerCase()
                    && this.insertChainUid(value.toUpperCase());
                if (!exact(routing, ["status", "nodes"]) || !Array.isArray(routing.nodes)
                    || routing.nodes.length > 1024 || !integer(result.part_count, 0, 128)) return false;
                const ids = new Set();
                for (const node of routing.nodes) {
                    const fields = ["id", "kind", "successors"];
                    if (!node || !uid(node.id) || ids.has(node.id) || !Array.isArray(node.successors)
                        || node.successors.length > 32 || !node.successors.every(uid)) return false;
                    if (node.kind === "splitter") {
                        fields.push("number");
                        if (node.number !== null && !integer(node.number, 0, 4294967295)) return false;
                    } else if (node.kind === "slot") {
                        fields.push("slot_index", "slot_id", "device_name");
                        if (!integer(node.slot_index, 0, result.part_count - 1) || !uid(node.slot_id)
                            || typeof node.device_name !== "string" || !node.device_name
                            || node.device_name.length > 512 || /[\x00-\x1f\x7f-\x9f]/.test(node.device_name)) return false;
                    } else if (node.kind !== "merger") return false;
                    if (!exact(node, fields)) return false;
                    ids.add(node.id);
                }
                if (routing.nodes.some(node => node.successors.some(id => id === node.id || !ids.has(id)))) return false;
            } else if (!exact(routing, ["status"]) || ["absent", "unavailable"].indexOf(routing.status) < 0) return false;
            fields.push("routing");
        }
        return exact(result, common.concat(fields)) && result.ok === true
            && result.outcome === (args.action === "capture" ? "observed" : "applied_unverified")
            && result.scope === "insert_chain_state" && result.format === "host_multipreset_v1" && result.version === 1
            && result.verified === false && result.effects_verified === false && result.atomic_snapshot === false
            && exact(result.folder, ["object_uid", "class_uid", "native_class", "object_id"])
            && this.insertChainUid(result.folder.object_uid)
            && (result.folder.class_uid === null || this.insertChainUid(result.folder.class_uid))
            && result.folder.native_class === "AudioInsertFolder" && result.folder.object_id === "Inserts"
            && (args.expected_folder === undefined || result.folder.object_uid === args.expected_folder)
            && typeof result.token === "string" && /^[0-9A-F]{64}$/.test(result.token)
            && (args.action === "capture" || result.token === args.token)
            && (args.action === "release" ? result.released === true
                : integer(result.byte_count, 1, 16777216) && integer(result.part_count, 0, 128)
                    && typeof result.sha256 === "string" && /^[0-9A-Fa-f]{64}$/.test(result.sha256)
                    && (args.action !== "restore" || result.load_accepted === true));
    }

    insertChainRequest(args) {
        let dispatched = false;
        const failure = outcome => ({ ok: false, outcome: outcome, error: {
            code: "native_insert_chain_failed", message: "The guarded native insert-chain request did not complete" } });
        try {
            if (!this.insertChainArguments(args)) return failure("not_applied");
            const bridge = this.component.bridge;
            const before = bridge && bridge.requestContext;
            const finite = value => typeof value === "string" && value.length > 0 && value.length <= 128
                && !/[\x00-\x1f\x7f-\x9f]/.test(value);
            if (!before || !finite(before.session) || !finite(before.document) || !this.sameContext(before)
                || typeof bridge.mixerChannel !== "function") return failure("not_applied");
            const channel = bridge.mixerChannel(args.channel);
            if (!this.sameContext(before) || !channel || channel.bridgeError !== undefined
                || typeof channel.find !== "function") return failure("not_applied");
            const folder = channel.find("Inserts");
            if (!this.sameContext(before) || !folder || typeof folder !== "object") return failure("not_applied");
            if (typeof Host === "undefined" || !Host.Objects) return failure("not_applied");
            const objects = Host.Objects;
            let service = typeof objects.getObjectByName === "function" ? objects.getObjectByName("FenderMcpNative") : null;
            if (!this.sameContext(before)) return failure("not_applied");
            if (!service && typeof objects.getObjectByUrl === "function") service = objects.getObjectByUrl("object://FenderMcpNative/", true);
            if (!this.sameContext(before) || !service || typeof service.capabilities !== "function"
                || typeof service.request !== "function") return failure("not_applied");
            const capability = this.parse(service.capabilities());
            if (!this.sameContext(before) || !capability.ok || capability.api !== "fender-mcp-native-v1"
                || capability.insert_chain_api !== "guarded_folder_collection_v1"
                || (args.include_routing === true && capability.insert_chain_routing_api !== "host_fxgraph_v1")) return failure("not_applied");
            const request = { operation: "insert_chain_" + args.action, bridge_session: before.session, document_epoch: before.document };
            if (args.expected_folder !== undefined) request.expected_folder = args.expected_folder;
            if (args.include_routing === true) request.include_routing = true;
            if (args.action !== "capture") request.token = args.token;
            let auxiliary;
            if (args.action === "capture") {
                if (typeof Host.Url !== "function") return failure("not_applied");
                auxiliary = Host.Url("");
                if (!auxiliary || typeof auxiliary !== "object") return failure("not_applied");
            }
            if (!this.sameContext(before)) return failure("not_applied");
            const body = JSON.stringify(request);
            dispatched = true;
            const result = this.parse(args.action === "capture" ? service.request(folder, body, auxiliary) : service.request(folder, body));
            if (!this.sameContext(before) || !this.insertChainResult(result, args)) return failure("unknown");
            return result.ok ? result : failure(result.outcome);
        } catch (_) {
            return failure(dispatched ? "unknown" : "not_applied");
        }
    }

    cvStructureTyped(value) {
        if (value === null) return true;
        if (!this.guiExact(value,["variant_tag","data"]) || !this.guiInteger(value.variant_tag,-32768,32767)) return false;
        const data=value.data,tag=value.variant_tag & 15;
        if (!data || typeof data !== "object") return false;
        if (data.kind === "empty") return tag === 0 && this.guiExact(data,["kind"]);
        if (data.kind === "integer") {
            if (tag !== 1) return false;
            if (this.guiExact(data,["kind","value"])) return Number.isSafeInteger(data.value) && !Object.is(data.value,-0);
            if (!this.guiExact(data,["kind","exact_decimal"]) || typeof data.exact_decimal !== "string" || !/^-?[1-9][0-9]*$/.test(data.exact_decimal)) return false;
            const negative=data.exact_decimal.charAt(0) === "-",digits=negative?data.exact_decimal.slice(1):data.exact_decimal;
            return (digits.length>16 || digits.length === 16 && digits>"9007199254740991")
                && (digits.length<19 || digits.length === 19 && digits<=(negative?"9223372036854775808":"9223372036854775807"));
        }
        if (data.kind === "float" || data.kind === "non_finite_float") {
            if (tag !== 2 || typeof data.bits_hex !== "string" || !/^[0-9A-F]{16}$/.test(data.bits_hex)) return false;
            const finite=(parseInt(data.bits_hex.slice(0,3),16)&2047)!==2047;
            if (data.kind === "non_finite_float") return !finite && this.guiExact(data,["kind","bits_hex"]);
            if (!finite || !this.guiExact(data,["kind","value","bits_hex"]) || typeof data.value !== "number" || !Number.isFinite(data.value)) return false;
            const view=new DataView(new ArrayBuffer(8));view.setFloat64(0,data.value);
            const bits=("00000000"+view.getUint32(0).toString(16)).slice(-8)+("00000000"+view.getUint32(4).toString(16)).slice(-8);
            return bits.toUpperCase() === data.bits_hex;
        }
        if (data.kind === "text") return tag === 3 && this.guiExact(data,["kind","value"]) && typeof data.value === "string" && data.value.length<=4096 && data.value.indexOf("\0")<0 && Number.isFinite(this.externalMenuTextBytes(data.value));
        if (data.kind === "opaque_object") return tag === 4 && this.guiExact(data,["kind","present"]) && typeof data.present === "boolean";
        return tag>4 && data.kind === "unsupported" && this.guiExact(data,["kind","tag"]) && data.tag === tag;
    }
    cvStructureParameter(value,index) {
        if (!this.guiExact(value,["index","name","tag","kind","enabled","read_only","value","min","max","default","normalized","display"])
            || value.index !== index || typeof value.name !== "string" || value.name.indexOf("\0")>=0 || this.externalMenuTextBytes(value.name)>512
            || !this.guiInteger(value.tag,-2147483648,2147483647) || typeof value.enabled !== "boolean" || typeof value.read_only !== "boolean"
            || typeof value.display !== "string" || value.display.length>4096 || value.display.indexOf("\0")>=0 || !Number.isFinite(this.externalMenuTextBytes(value.display))
            || ["value","min","max","default"].some(key=>!this.cvStructureTyped(value[key]))) return false;
        if (["Toggle","Integer","Float","String","List","Command","Color","Image","Segments","Scroll","TextModel"].indexOf(value.kind)<0
            && !(typeof value.kind === "string" && /^Unknown\(-?(0|[1-9][0-9]*)\)$/.test(value.kind) && this.guiInteger(Number(value.kind.slice(8,-1)),-2147483648,2147483647))) return false;
        const normalized=value.normalized;
        if (normalized && normalized.kind === "not_applicable") return this.guiExact(normalized,["kind"]);
        return this.guiExact(normalized,["kind","bits_hex"]) && ["float32","non_finite_float32"].indexOf(normalized.kind)>=0
            && typeof normalized.bits_hex === "string" && /^[0-9A-F]{8}$/.test(normalized.bits_hex)
            && (((parseInt(normalized.bits_hex.slice(0,3),16)&2040)!==2040) === (normalized.kind === "float32"));
    }
    cvStructureTextBytes(value) {
        return this.externalMenuTextBytes(value.name)+this.externalMenuTextBytes(value.display)
            + ["value","min","max","default"].reduce((total,key)=>total+(value[key] && value[key].data.kind === "text" ? this.externalMenuTextBytes(value[key].data.value):0),0);
    }
    cvStructureRequest(request) {
        return this.guiExact(request,["operation","expected_instance"]) && request.operation === "cv_port_structure_inspect"
            && typeof request.expected_instance === "string" && /^[0-9A-F]{8}-[0-9A-F]{4}-[0-9A-F]{4}-[0-9A-F]{4}-[0-9A-F]{12}$/.test(request.expected_instance)
            && request.expected_instance !== "00000000-0000-0000-0000-000000000000";
    }
    cvStructureFailure(dispatched, result) {
        const known = result && result.ok === false && result.outcome === "not_applied" && result.phase === "before_prepare"
            && this.guiExact(result.error,["code","message"]) && typeof result.error.code === "string" && result.error.code.length > 0 && result.error.code.length <= 64
            && typeof result.error.message === "string" && result.error.message.length <= 512
            && (result.native_outcome === undefined || result.native_outcome === "not_applied")
            && Object.keys(result).every(k=>["ok","outcome","native_outcome","phase","error"].indexOf(k)>=0);
        const outcome = !dispatched || known ? "not_applied" : "unknown";
        return {ok:false,outcome:outcome,native_outcome:outcome,phase:outcome === "not_applied" ? "before_prepare" : "unknown",
            error:{code:"cv_structure_unconfirmed",message:"The exact closed CV structure observation was not established"}};
    }
    cvStructureResult(result, request) {
        const keys=["ok","outcome","operation","source","instance","scope","phase","prepare_calls","cleanup_calls","cleanup_returned","cleanup_elapsed_ms","parent_before","parent_after","parent_details","child_count","children","observation_complete","status","retained_text_bytes","limits","assignment_values_observed","routing_verified","selection_authority","can_set_via_this_action","mutation_capability","atomic_snapshot","audio_verified","persistence_verified"];
        if (!this.cvStructureRequest(request) || !this.guiExact(result,keys) || result.ok !== true || result.outcome !== "observed"
            || result.operation !== "cv_port_structure_inspect" || result.source !== "dsp" || result.scope !== "fixed_output01_direct_nested_parameters"
            || result.phase !== "closed_checked" || result.prepare_calls !== 1 || result.cleanup_calls !== 1 || result.cleanup_returned !== true || !Number.isInteger(result.cleanup_elapsed_ms) || result.cleanup_elapsed_ms<0 || result.cleanup_elapsed_ms>2000
            || !this.guiExact(result.instance,["object_uid","class_uid","native_class","object_id"]) || result.instance.object_uid !== request.expected_instance
            || result.instance.class_uid !== "EDCD22A5-A01E-4EA6-9FE4-2BB1AB243E85" || result.instance.native_class !== "AudioSynth" || result.instance.object_id !== "CV Instrument"
            || ["assignment_values_observed","routing_verified","selection_authority","can_set_via_this_action","mutation_capability","atomic_snapshot","audio_verified","persistence_verified"].some(k=>result[k] !== false)
            || !Number.isInteger(result.child_count) || result.child_count < 0 || result.child_count > 2147483647 || !Array.isArray(result.children)
            || result.children.length > 32 || JSON.stringify(result.parent_before) !== JSON.stringify(result.parent_after)
            || !this.cvStructureParameter(result.parent_before,0) || result.parent_before.name !== "portAssignment" || result.parent_before.tag !== 100 || result.parent_before.kind !== "List"
            || !this.guiExact(result.limits,["deadline_ms","parents","depth","children","name_bytes","text_utf16_units","total_child_text_bytes","encoded_response_bytes"])
            || ["deadline_ms","parents","depth","children","name_bytes","text_utf16_units","total_child_text_bytes","encoded_response_bytes"].some((key,index)=>result.limits[key] !== [2000,1,1,32,512,4096,32768,262144][index])
            || !this.guiExact(result.parent_details,["precision","storable","mutable","store_list_value","read_only","can_undo","list_interface","structured_interface"])
            || !this.guiInteger(result.parent_details.precision,-2147483648,2147483647) || result.parent_details.structured_interface !== true
            || ["storable","mutable","store_list_value","read_only","can_undo","list_interface"].some(key=>typeof result.parent_details[key] !== "boolean")
            || !Number.isInteger(result.retained_text_bytes) || result.retained_text_bytes < 0 || result.retained_text_bytes > 32768
            || this.rumbleSerializationBytes(result)>262144) return false;
        return result.child_count > 32
            ? result.children.length === 0 && result.observation_complete === false && result.status === "child_limit" && result.retained_text_bytes === 0
            : result.children.length === result.child_count && result.observation_complete === true && result.status === "complete"
                && result.children.every((child,index)=>this.cvStructureParameter(child,index))
                && result.children.reduce((bytes,child)=>bytes+this.cvStructureTextBytes(child),0) === result.retained_text_bytes;
    }

    cvPresetApplyRequest(request) {
        return this.guiExact(request, ["operation", "catalog_token", "index", "expected_instance"])
            && typeof request.catalog_token === "string" && /^[0-9A-F]{64}$/.test(request.catalog_token)
            && this.guiInteger(request.index, 0, 4095)
            && typeof request.expected_instance === "string"
            && /^[0-9A-Fa-f]{8}(?:-[0-9A-Fa-f]{4}){3}-[0-9A-Fa-f]{12}$/.test(request.expected_instance)
            && request.expected_instance !== "00000000-0000-0000-0000-000000000000";
    }

    cvPresetApplyFailure(dispatched, parsed) {
        const refused = parsed && parsed.ok === false && parsed.outcome === "not_applied"
            && parsed.load_accepted === undefined && parsed.cv_preset_settings === undefined
            && parsed.error && typeof parsed.error.code === "string" && typeof parsed.error.message === "string";
        const unknown = dispatched && !refused;
        return { ok: false, outcome: unknown ? "unknown" : "not_applied",
            error: { code: "cv_preset_settings_request_failed",
                message: unknown ? "The CV preset settings load outcome could not be established"
                    : "CV preset settings request was refused before loading" } };
    }

    request(device, request, auxiliary, beforeDispatch) {
        let dispatched = false;
        let parsed = null;
        const guiComparison = request.operation === "parameter_details" && request.compare_gui === true;
        const guiEdit = request.operation === "edit_chorder_autofill";
        const guiLearning = request.operation === "chorder_learning_get" || request.operation === "edit_chorder_model";
        const guiLearningSet = request.operation === "edit_chorder_model";
        const chorderChords = request.operation === "chorder_chords_get";
        const chorderAudition = request.operation === "chorder_audition_lane";
        const multiChildFilterEnv = request.operation === "multi_child_filter_env_set";
        const rumbleSerialization = request.operation === "rumble_serialization_inspect";
        const processorState = this.processorStateProfile(request.operation);
        const rumbleParameters = request.operation === "rumble_parameters_read";
        const rumbleNamedParameters = request.operation === "rumble_named_parameters_read";
        const externalMenu = request.operation === "external_port_menu";
        const stereoSendChange = request.operation === "external_stereo_send_set";
        const stereoSendUnavailable = () => ({
            ok: false, outcome: "not_applied", diagnostic: stereoSendChangeTrace("native_wiring", false),
        });
        const cvStructure = request.operation === "cv_port_structure_inspect";
        const scopeRemove = request.operation === "scope_sidechain_assignment_remove";
        const scopeCreate = request.operation === "scope_sidechain_assignment_create";
        const scopeEdit = scopeRemove || scopeCreate;
        const scopeAssignment = scopeEdit || request.operation === "scope_sidechain_assignment_get";
        const scopeCapture = request.operation === "scope_held_capture_get";
        const scopePage = scopeCapture && request.page !== undefined;
        const scopeAssignmentFailure = () => ({
            ok: false, outcome: scopeEdit && dispatched ? "unknown" : "not_applied", error: {
                code: "scope_sidechain_assignment_unavailable", message: "The exact Scope assignment could not be established",
            },
        });
        const cvPresetApply = request.operation === "apply_cv_preset_settings";
        const serum2Preset = request.operation === "serum2_preset_apply";
        const serum2Failure = outcome => ({ ok: false, outcome, error: {
            code: "serum2_preset_apply_failed", message: "The native Serum preset application could not be established",
        } });
        const insertGraphEdit = this.insertGraphNodeFields(request.operation) !== null;
        const nestedSplitterRemove = request.operation === "insert_splitter_remove_empty_nested"
            || request.operation === "insert_splitter_remove_one_lane_nested";
        const multiAddMaiTai = request.operation === "multi_add_mai_tai";
        try {
            if (insertGraphEdit && !this.insertGraphEditRequest(request)) throw new Error("invalid insert graph edit request");
            if (cvPresetApply && !this.cvPresetApplyRequest(request)) throw new Error("invalid fixed CV settings apply request");
            if (scopeAssignment && (!this.guiExact(request, scopeRemove
                ? ["operation", "expected_instance", "expected_send"] : ["operation", "expected_instance"])
                || !this.insertChainUid(request.expected_instance)
                || (scopeRemove && !this.insertChainUid(request.expected_send)))) return scopeAssignmentFailure();
            if (scopeCapture && (!this.guiExact(request, scopePage
                ? ["operation", "expected_instance", "page"] : ["operation", "expected_instance"])
                || !this.insertChainUid(request.expected_instance)
                || (scopePage && !this.scopeCapturePageRequest(request.page))))
                throw new Error("invalid Scope held-capture request");
            if (cvStructure && !this.cvStructureRequest(request)) throw new Error("invalid fixed CV structure request");
            if (rumbleNamedParameters && !this.rumbleNamedParametersRequest(request)) throw new Error("invalid fixed Rumble named request");
            if (rumbleParameters && !this.rumbleParametersRequest(request)) throw new Error("invalid fixed Rumble parameter request");
            if (processorState && !this.processorStateRequest(request)) throw new Error("invalid fixed processor state request");
            if (rumbleSerialization && !this.rumbleSerializationRequest(request)) throw new Error("invalid fixed Rumble serialization request");
            if (externalMenu && !this.externalMenuRequest(request)) throw new Error("invalid fixed External menu request");
            if (stereoSendChange && (!this.guiExact(request, ["operation", "expected_instance", "destination"])
                || !this.insertChainUid(request.expected_instance) || !["main", "none"].includes(request.destination)))
                return stereoSendUnavailable();
            if (chorderChords && !this.chorderChordsRequest(request)) throw new Error("invalid fixed Chorder chord-page request");
            if (multiChildFilterEnv && !this.multiChildFilterEnvRequest(request)) throw new Error("invalid fixed Mai Tai Filter Env request");
            if (request.operation === "parameter_details" && request.compare_gui !== undefined
                && (typeof request.compare_gui !== "boolean" || (guiComparison && !this.guiComparisonRequest(request))))
                throw new Error("invalid finite native GUI comparison request");
            if (guiEdit && !this.guiEditRequest(request)) throw new Error("invalid finite native Chorder GUI edit request");
            if (guiLearning && !this.guiLearningRequest(request)) throw new Error("invalid fixed Chorder learning request");
            if (request.operation === "model_catalog" && !this.modelRequest(request)) throw new Error("invalid finite native model request");
            if (request.operation === "edit_numeric_parameter" && !this.numericEditRequest(request)) throw new Error("invalid finite native edit request");
            const needsAuxiliary = scopeAssignment || serum2Preset || request.operation === "inspect_aux"
                || (request.operation === "presets" && request.catalog_token === undefined);
            if (needsAuxiliary ? !auxiliary || typeof auxiliary !== "object" : auxiliary !== undefined)
                throw new Error("native auxiliary object is required only for initial presets or fixed auxiliary inspection");
            const before = this.component.bridge && this.component.bridge.requestContext;
            if (!this.sameContext(before)) {
                if (stereoSendChange) return stereoSendUnavailable();
                throw new Error("native request requires the current bridge document lease");
            }
            if (typeof Host === "undefined" || !Host.Objects) {
                if (stereoSendChange) return stereoSendUnavailable();
                if (scopeAssignment || serum2Preset || chorderAudition || multiChildFilterEnv || guiLearning || externalMenu || rumbleNamedParameters || cvStructure || cvPresetApply || insertGraphEdit) throw new Error("matching native extension unavailable");
                return guiComparison ? this.guiComparisonFailure("native GUI comparison requires the matching native extension") : null;
            }
            const objects = Host.Objects;
            let service = typeof objects.getObjectByName === "function" ? objects.getObjectByName("FenderMcpNative") : null;
            if (!service && typeof objects.getObjectByUrl === "function") service = objects.getObjectByUrl("object://FenderMcpNative/", true);
            if (!service) {
                if (stereoSendChange) return stereoSendUnavailable();
                if (scopeAssignment || serum2Preset || chorderAudition || multiChildFilterEnv || guiLearning || externalMenu || rumbleNamedParameters || cvStructure || cvPresetApply || insertGraphEdit) throw new Error("matching native extension unavailable");
                return guiComparison ? this.guiComparisonFailure("native GUI comparison requires the matching native extension") : null;
            }
            if (typeof service.capabilities !== "function" || typeof service.request !== "function") {
                if (stereoSendChange) return stereoSendUnavailable();
                throw new Error("native methods unavailable");
            }
            const capability = this.parse(service.capabilities());
            if (!capability || !capability.ok || capability.api !== "fender-mcp-native-v1") {
                if (stereoSendChange) return stereoSendUnavailable();
                throw new Error("unsupported native API");
            }
            if (multiAddMaiTai && capability.multi_add_mai_tai_api !== "single_child_multi_v1")
                throw new Error("unsupported stock Multi Instrument insertion API");
            if (request.operation === "insert_slot_move" && capability.insert_slot_move_api !== "same_graph_move_v1")
                throw new Error("unsupported insert slot move API");
            if (request.operation === "insert_slot_remove" && capability.insert_slot_remove_api !== "middle_slot_remove_v1")
                throw new Error("unsupported exact middle insert slot removal API");
            if (request.operation === "insert_slot_move" && request.branch !== undefined
                && capability.insert_slot_empty_branch_api !== "same_graph_empty_branch_v1")
                throw new Error("unsupported empty Splitter branch move API");
            if (request.operation === "insert_splitter_add" && capability.insert_splitter_add_api !== "slot_merger_splitter_add_v1")
                throw new Error("unsupported insert Splitter add API");
            if (request.operation === "insert_splitter_remove" && capability.insert_splitter_remove_api !== "nested_splitter_remove_v1")
                throw new Error("unsupported insert Splitter remove API");
            if (request.operation === "insert_splitter_remove" && request.first_branch_tail_node !== undefined
                && capability.insert_splitter_remove_first_branch_tail_api !== "first_branch_tail_v1")
                throw new Error("unsupported two-effect first Splitter branch removal API");
            if (request.operation === "insert_splitter_remove" && request.second_branch_tail_node !== undefined
                && capability.insert_splitter_remove_second_branch_tail_api !== "second_branch_tail_v1")
                throw new Error("unsupported two-effect second Splitter branch removal API");
            if (request.operation === "insert_splitter_remove" && request.first_branch_tail_node !== undefined
                && request.second_branch_tail_node !== undefined
                && capability.insert_splitter_remove_both_branch_tails_api !== "both_branch_tails_v1")
                throw new Error("unsupported Splitter removal with two effects on each branch");
            if (request.operation === "insert_splitter_remove" && request.branch_continuations !== undefined
                && capability.insert_splitter_remove_ordered_continuations_api !== "three_effect_lane_v1")
                throw new Error("unsupported Splitter removal with one three-effect branch");
            if (request.operation === "insert_splitter_remove_empty_nested"
                && capability.insert_splitter_remove_empty_nested_api !== "empty_nested_splitter_remove_v1")
                throw new Error("unsupported empty nested Splitter remove API");
            if (request.operation === "insert_splitter_remove_one_lane_nested"
                && capability.insert_splitter_remove_one_lane_nested_api !== "one_lane_nested_splitter_remove_v1")
                throw new Error("unsupported one-lane nested Splitter remove API");
            if (stereoSendChange && capability.stereo_send_set_api !== "stereo_send_v1")
                return stereoSendUnavailable();
            if (scopeCapture && capability.scope_held_capture_api !== "held_800_v1")
                throw new Error("unsupported Scope held-capture API");
            if (scopePage && capability.scope_held_capture_page_api !== "held_pages_v1")
                throw new Error("unsupported Scope held-capture page API");
            if (scopeAssignment && capability.scope_sidechain_assignment_api !== "authored_scope_assignment_v1")
                return scopeAssignmentFailure();
            if (scopeRemove && capability.scope_sidechain_assignment_remove_api !== "recorded_scope_send_remove_v1")
                return scopeAssignmentFailure();
            if (scopeCreate && capability.scope_sidechain_assignment_create_api !== "recorded_scope_send_create_v1")
                return scopeAssignmentFailure();
            if (serum2Preset && capability.serum2_preset_apply_api !== "vst3_single_component_v1")
                return serum2Failure("not_applied");
            if (cvPresetApply && capability.cv_preset_settings_apply_api !== "cv_primary_settings_v1")
                throw new Error("unsupported CV preset settings apply API");
            if (chorderAudition && capability.chorder_audition_api !== "fixed_midi60_v1") throw new Error("unsupported native Chorder audition API");
            if (multiChildFilterEnv && capability.multi_child_filter_env_set_api !== "mai_tai_filter_env_v1") throw new Error("unsupported native Mai Tai Filter Env API");
            if (guiEdit && capability.gui_edit_api !== "chorder_autofill_v1") throw new Error("unsupported native Chorder GUI edit API");
            if (guiLearning && capability.gui_model_edit_api !== "chorder_learning_controls_v1") throw new Error("unsupported native Chorder learning API");
            if (request.operation === "edit_numeric_parameter" && capability.numeric_edit_api !== "chorder_autofill_v1") throw new Error("unsupported native numeric edit API");
            if (!this.sameContext(before)) {
                if (stereoSendChange) return stereoSendUnavailable();
                throw new Error("native request requires the current open document");
            }
            let body;
            if (multiAddMaiTai) {
                const { track, ...nativeRequest } = request;
                body = JSON.stringify(nativeRequest);
            } else {
                body = JSON.stringify(request);
            }
            const vendorApply = request.operation === "fabfilter_preset_apply";
            if (vendorApply && capability.fabfilter_preset_apply_api !== "pro_q_4_file_v1")
                throw new Error("unsupported FabFilter preset apply API");
            if (body.length > (vendorApply ? 163840 : 16384)) throw new Error("native request exceeds the supported size");
            if (chorderAudition && ["preflight", "press"].includes(request.phase)) {
                const transport = this.component.bridge.song().transport;
                if (!transport || transport.playing !== false || transport.recording !== false)
                    throw new Error("stop playback and recording before Chorder audition");
            }
            if (multiChildFilterEnv) {
                const transport = this.component.bridge.song().transport;
                if (!transport || transport.playing !== false || transport.recording !== false)
                    throw new Error("stop playback and recording before setting Mai Tai Filter Env");
                if (typeof beforeDispatch !== "function" || !beforeDispatch() || !this.sameContext(before))
                    throw new Error("the selected Multi Instrument track or document changed before dispatch");
            }
            if (multiAddMaiTai) {
                const bridge = this.component.bridge;
                if (!bridge || typeof bridge.pluginMultiAddMaiTaiLease !== "function"
                    || bridge.pluginMultiAddMaiTaiLease(request.document_token) !== true)
                    throw new Error("The document or stopped transport changed before insertion");
                const current = this.component.instrumentOf({ track: request.track }, true);
                if (current.error || current.device !== device)
                    throw new Error("The selected track's native instrument changed before insertion");
            }
            if ((nestedSplitterRemove || scopeAssignment || scopeCapture)
                && (typeof this.component.bridge.insertGraphTransportStopped !== "function"
                    || !this.component.bridge.insertGraphTransportStopped() || !this.sameContext(before)))
                throw new Error("A current document with stopped playback and recording is required");
            dispatched = true;
            const result = this.parse(needsAuxiliary ? service.request(device, body, auxiliary) : service.request(device, body));
            parsed = result;
            if (!this.sameContext(before)) {
                if (stereoSendChange) {
                    const diagnostic = stereoSendReadTrace(result.diagnostic) || stereoSendChangeTrace("native_reply_context", true);
                    if (diagnostic.failure_phase === null || !result.diagnostic) diagnostic.failure_phase = "native_reply_context";
                    return { ok: false, outcome: "unknown", diagnostic };
                }
                throw new Error("document changed during native request");
            }
            if (stereoSendChange) {
                if (result.ok === false && result.outcome === "not_applied" && result.diagnostic === undefined)
                    return { ok: false, outcome: "not_applied", diagnostic: { ...stereoSendChangeTrace("native_admission", false), dispatch_attempted: true } };
                if (!stereoSendReadTrace(result.diagnostic))
                    return { ok: false, outcome: "unknown", diagnostic: stereoSendChangeTrace("native_reply", true) };
            }
            if (insertGraphEdit && !this.insertGraphEditResult(result, request)) throw new Error("invalid insert graph edit receipt");
            if (multiChildFilterEnv && !this.multiChildFilterEnvResult(result, request)) throw new Error("invalid native Mai Tai Filter Env receipt");
            if (cvStructure) {
                if (result.ok === false) return this.cvStructureFailure(true,result);
                if (!this.cvStructureResult(result,request)) throw new Error("invalid CV structure lifecycle result");
            }
            if (externalMenu) {
                if (result.ok === false) return this.externalMenuFailure(true, result);
                if (!this.externalMenuResult(result, request)) return this.externalMenuFailure(true, null);
            }
            if (rumbleNamedParameters && !this.rumbleNamedParametersResult(result, request)) return this.rumbleNamedParametersFailure();
            if (rumbleParameters && !this.rumbleParametersResult(result, request)) return this.rumbleParametersFailure();
            if (processorState && !this.processorStateResult(result, request)) return this.processorStateFailure(processorState);
            if (rumbleSerialization && !this.rumbleSerializationResult(result, request)) return this.rumbleSerializationFailure();
            if (scopeAssignment && result.ok === false && ["not_applied", "unknown"].includes(result.outcome)
                && result.error && typeof result.error.message === "string") return result;
            if (scopeEdit) {
                if (result.ok !== true || result.operation !== request.operation || result.outcome !== "applied_unverified"
                    || result.recorded !== true
                    || (scopeRemove ? result.removed_send !== request.expected_send : !this.insertChainUid(result.created_send))
                    || !result.instance
                    || result.instance.object_uid !== request.expected_instance
                    || result.instance.native_class !== "AudioEffect"
                    || result.instance.class_uid !== "36322412-AD90-4EE0-B63C-37929566B081"
                    || result.error != null) return scopeAssignmentFailure();
                return result;
            }
            if (scopeAssignment && (result.ok !== true || result.operation !== request.operation
                || result.outcome !== "observed" || result.scope !== "authored_native_assignment"
                || !["source_absent", "source_unassigned", "assignment_mismatch", "assigned_to_exact_scope"].includes(result.state)
                || !result.instance || result.instance.object_uid !== request.expected_instance
                || result.instance.class_uid !== "36322412-AD90-4EE0-B63C-37929566B081"
                || result.instance.native_class !== "AudioEffect" || result.error != null
                || (result.send_node != null && !this.insertChainUid(result.send_node)))) return scopeAssignmentFailure();
            if (chorderChords) {
                if (result.ok === false) return this.chorderChordsFailure(result.error);
                if (!this.chorderChordsResult(result, request)) throw new Error("invalid stored Chorder chord-page result");
            }
            if (guiComparison) {
                if (!result.ok) {
                    if (result.outcome !== "not_applied") throw new Error("invalid native GUI read failure outcome");
                    return this.guiComparisonFailure(result.error && result.error.message || "native GUI comparison unavailable", result.gui_comparison);
                }
                if (result.ok !== true || result.outcome !== "observed" || result.source !== "dsp"
                    || (result.error !== undefined && result.error !== null) || (result.native_error !== undefined && result.native_error !== null)
                    || (result.errors !== undefined && (!Array.isArray(result.errors) || result.errors.length !== 0))
                    || (result.native_outcome !== undefined && result.native_outcome !== "observed")
                    || (result.mutation_capability !== undefined && result.mutation_capability !== false)
                    || result.verified !== undefined || result.effects_verified !== undefined || result.token !== undefined
                    || !result.instance || result.instance.class_uid !== "D2D9B002-12FC-4F1D-AFDA-70336D1DC108"
                    || !this.guiComparisonReport(result.gui_comparison, request.include_owner))
                    throw new Error("invalid native GUI comparison result");
            }
            if (guiEdit && (!this.guiEditResult(result, request) || (result.ok === true
                && (!result.instance || result.instance.class_uid !== "D2D9B002-12FC-4F1D-AFDA-70336D1DC108"))))
                throw new Error("invalid native Chorder GUI edit result");
            if (guiLearning && !this.guiLearningResult(result, request)) throw new Error("invalid native Chorder learning result");
            if (request.operation === "edit_numeric_parameter" && !this.numericEditResult(result)) throw new Error("invalid native numeric edit result");
            if (result.ok && (!result.instance || typeof result.instance.object_uid !== "string" || !result.instance.object_uid || typeof result.instance.class_uid !== "string" || !result.instance.class_uid)) throw new Error("native target identity unavailable");
            if (result.ok && request.expected_instance !== undefined && result.instance.object_uid !== request.expected_instance) throw new Error("native target instance changed");
            if (scopeCapture && result.ok && (result.outcome !== "observed"
                || result.instance.native_class !== "AudioEffect"
                || result.instance.class_uid !== "36322412-AD90-4EE0-B63C-37929566B081"
                || !this.scopeCaptureReply(result, scopePage ? request.page : undefined)))
                throw new Error("invalid Scope held-capture reply");
            if (result.ok && request.operation === "model_catalog" && !this.modelResult(result, request)) throw new Error("invalid native current-selector model list contract");
            if (result.ok && request.operation === "set_parameter" && (typeof result.verified !== "boolean" || !result.before || typeof result.before !== "object" || !result.after || typeof result.after !== "object")) throw new Error("native mutation readback unavailable");
            if (result.ok && request.operation === "pedalboard_slot_swap"
                && (result.outcome !== "applied_unverified" || result.operation !== request.operation
                    || result.instance.class_uid !== "BC9129B4-EC67-41B8-96DE-EC128D5FE54D"
                    || result.instance.native_class !== "AudioEffect"
                    || result.verified !== false || result.effects_verified !== false
                    || (request.expected_rack_sha256 !== undefined && result.serialized_payload_verified !== true)
                    || JSON.stringify(result.slots) !== JSON.stringify([request.first_slot, request.second_slot])
                    || JSON.stringify(result.before) !== JSON.stringify([request.expected_first_model, request.expected_second_model])
                    || JSON.stringify(result.after) !== JSON.stringify([request.expected_second_model, request.expected_first_model])))
                throw new Error("invalid Pedalboard exchange receipt");
            if (result.ok && request.operation === "parameter_action"
                && (result.action !== request.action || result.source !== "dsp" || result.outcome !== "applied_unverified"
                    || ["swap_filter_frequencies", "reset_meter_hold", "reset_meter_loudness", "reset_minimum_reduction", "retrigger_scope", "clear_chorder_selected"].indexOf(request.action) < 0
                    || (request.action === "clear_chorder_selected"
                        ? result.instance.native_class !== "MusicEffect"
                            || result.instance.class_uid !== "D2D9B002-12FC-4F1D-AFDA-70336D1DC108" || result.param !== "chorder.clear"
                            || !result.before || result.before.tag !== 9 || !result.after || result.after.tag !== 9
                        : request.action === "retrigger_scope"
                        ? result.instance.native_class !== "AudioEffect"
                            || result.instance.class_uid !== "36322412-AD90-4EE0-B63C-37929566B081" || result.param !== "trigRetrig"
                        : request.action === "reset_minimum_reduction"
                        ? result.instance.native_class !== "AudioEffect"
                            || !((result.instance.class_uid === "61B18D53-26FA-4220-8614-89944A1990EC" && result.param === "resetmin")
                                || (result.instance.class_uid === "36F3F4D1-CBB4-4BF7-A7E3-EBCCED53718B" && result.param === "studiocomp.resetmin"))
                        : request.action !== "swap_filter_frequencies"
                            && (result.instance.class_uid !== "DF958D90-0196-434F-ADC3-1FC2BB7F4AF6"
                                || result.param !== (request.action === "reset_meter_hold" ? "resethold" : "resetloudness")))
                    || result.verified !== false || result.effects_verified !== false || result.upper_dispatched !== true
                    || result.reset_dispatched !== true || result.reset_verified !== true
                    || !result.before || typeof result.before !== "object" || !result.after || typeof result.after !== "object"
                    || !Array.isArray(result.effect_parameters)
                    || result.effect_parameters.length !== (request.action === "swap_filter_frequencies" ? 2 : 0)
                    || result.effect_parameters.some(name => typeof name !== "string" || !name || name.length > 512)))
                throw new Error("native action phase evidence unavailable");
            return result;
        } catch (error) {
            if (multiChildFilterEnv) {
                return { ok: false, outcome: dispatched ? "unknown" : "not_applied", error: {
                    code: "multi_child_filter_env_unconfirmed", message: "The native Mai Tai Filter Env change could not be established",
                } };
            }
            if (multiAddMaiTai) return {
                ok: false, outcome: dispatched ? "unknown" : "not_applied", dispatch_attempted: dispatched ? null : false,
                error: { code: dispatched ? "multi_add_mai_tai_unknown" : "multi_add_mai_tai_refused",
                    message: dispatched ? "The native Mai Tai insertion could not be confirmed" : String(error).slice(0, 512) },
            };
            if (serum2Preset) return serum2Failure(dispatched ? "unknown" : "not_applied");
            if (cvPresetApply) return this.cvPresetApplyFailure(dispatched, parsed);
            if (cvStructure) return this.cvStructureFailure(dispatched,null);
            if (scopeAssignment) return scopeAssignmentFailure();
            if (rumbleNamedParameters) return this.rumbleNamedParametersFailure();
            if (rumbleParameters) return this.rumbleParametersFailure();
            if (processorState) return this.processorStateFailure(processorState);
            if (rumbleSerialization) return this.rumbleSerializationFailure();
            if (externalMenu) return this.externalMenuFailure(dispatched, null);
            if (stereoSendChange) {
                const diagnostic = stereoSendReadTrace(parsed && parsed.diagnostic)
                    || stereoSendChangeTrace(dispatched ? "native_reply" : "native_wiring", dispatched);
                if (diagnostic.failure_phase === null) diagnostic.failure_phase = "native_reply";
                return { ok: false, outcome: dispatched ? "unknown" : "not_applied", diagnostic };
            }
            if (chorderChords) return this.chorderChordsFailure(null);
            if (guiLearning) return this.guiLearningFailure(error, guiLearningSet, dispatched, parsed);
            if (guiComparison) return this.guiComparisonFailure(error);
            if (guiEdit) {
                const failure = { ok: false, outcome: dispatched ? "unknown" : "not_applied", gui_value_verified: false,
                    persistence_verified: false, effects_verified: false, dsp_propagation_verified: false,
                    error: { code: "native_gui_edit_failed", message: String(error).slice(0, 512) } };
                if (parsed && this.numericEditPhase(parsed.edit_phase)) failure.edit_phase = parsed.edit_phase;
                return failure;
            }
            const failure = { ok: false, outcome: dispatched ? "unknown" : "not_applied", error: { code: "native_request_failed", message: String(error).slice(0, 512) },
                before: parsed && parsed.before, after: parsed && parsed.after, instance: parsed && parsed.instance, source: parsed && parsed.source };
            if (request.operation === "edit_numeric_parameter" && parsed && this.numericEditPhase(parsed.edit_phase)) failure.edit_phase = parsed.edit_phase;
            if (request.operation === "parameter_action") {
                failure.action = request.action;
                failure.effects_verified = false;
                failure.verified = false;
                failure.reset_verified = false;
                for (const phase of ["upper_dispatched", "reset_dispatched"])
                    if (parsed && typeof parsed[phase] === "boolean") failure[phase] = parsed[phase];
            }
            return failure;
        }
    }
}
