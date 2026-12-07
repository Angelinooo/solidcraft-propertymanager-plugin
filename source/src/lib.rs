wit_bindgen::generate!({ path: "wit", world: "panel-plugin" });
use craft::plugin::types::{Datum, FieldFailure, PluginError, Value as Cell};
use craft::plugin::ui::{self, ButtonSpec, Column, Declarations, DockZone, Layout, Node, PanelSpec, SelectionMode, TableSpec, UiEvent, Widget};
use craft::plugin::{commands,design_state};
use serde_json::{json,Value};
use std::collections::HashSet;
struct Plugin;
fn invalid(reason: impl ToString)->PluginError { PluginError::InvalidInput(FieldFailure{field:"selection".into(),reason:reason.to_string()}) }
fn call(cmd:&str,args:Value)->Result<Value,PluginError>{let s=commands::run(cmd,&args.to_string())?;serde_json::from_str(&s).map_err(invalid)}
fn selected_sketch(items:&[Value])->Result<u64,PluginError>{
 if items.is_empty(){return Err(invalid("Select an entity or constraint in the active sketch."));}
 if items.len()==1 && items[0]["type"]=="sketch_constraint" {
   let d=call("document.inspect",json!({"measure":false,"timeline":false,"bodies":false,"sketches":false}))?;
   return d["active_sketch"].as_u64().ok_or_else(||invalid("Open the sketch containing this constraint."));
 }
 let sid=items[0]["sketch"].as_u64().ok_or_else(||invalid("Select curves or points in the active sketch."))?;
 if items.iter().any(|i|i["sketch"].as_u64()!=Some(sid)|| !matches!(i["type"].as_str(),Some("sketch_curve"|"sketch_point"))) {return Err(invalid("Select entities from the same sketch."));}
 Ok(sid)
}
fn context()->Result<(Value,Vec<Value>),PluginError>{
 let sel=call("selection.get",json!({"detail":true}))?;let items=sel["items"].as_array().cloned().unwrap_or_default();
 let sid=selected_sketch(&items)?;let sk=call("sketch.inspect",json!({"sketch":sid}))?;
 if items[0]["type"]=="sketch_constraint" && !sk["constraints"].as_array().into_iter().flatten().any(|c|c["id"]==items[0]["id"]){return Err(invalid("The selected constraint is no longer in this sketch."));}
 Ok((sk,items))
}
fn refs(c:&Value)->Option<(Vec<usize>,Vec<usize>)>{
 let t=c["type"].as_str()?;
 let (pk,ck):(&[&str],&[&str])=match t {
 "coincident"|"horizontal_points"|"vertical_points"|"distance"|"distance_x"|"distance_y" => (&["p","q"],&[]),
 "point_on_curve"|"point_along"|"point_circle_distance" => (&["p"],&["c"]),
 "horizontal"|"vertical"|"length"|"line_angle" => (&[],&["l"]),
 "parallel"|"perpendicular"|"collinear"|"tangent"|"equal"|"concentric"|"angle"|"smooth"|"circle_circle_distance"|"slot_overall_length"|"pattern_radius" => (&[],&["a","b"]),
 "midpoint"|"point_line_distance"|"linear_diameter" => (&["p"],&["l"]),
 "symmetric" => (&["p","q"],&["l"]), "symmetric_lines"=>(&[],&["a","b","l"]),
 "fix"|"pierce"=>(&["p"],&[]), "radius"|"diameter"|"arc_sweep"|"arc_length"=>(&[],&["c"]),
 "line_circle_distance"=>(&[],&["l","c"]), _=>return None};
 let get=|ks:&[&str]|ks.iter().filter_map(|k|c[*k].as_u64().map(|n|n as usize)).collect();Some((get(pk),get(ck)))
}
fn rows(sk:&Value,items:&[Value])->Vec<Value>{
 if items.len()==1 && items[0]["type"]=="sketch_constraint" {return sk["constraints"].as_array().cloned().unwrap_or_default();}
 let points=sk["points"].as_array().cloned().unwrap_or_default();let curves=sk["curves"].as_array().cloned().unwrap_or_default();
 let mut ps=HashSet::new();let mut cs=HashSet::new();
 for item in items {let id=item["id"].as_str().unwrap_or("");if item["type"]=="sketch_point" {if let Some(i)=points.iter().position(|p|p["id"]==id){ps.insert(i);}}else if let Some(i)=curves.iter().position(|c|c["id"]==id){cs.insert(i);let curve=&curves[i];for key in ["start","end","center","major","apex"] {if let Some(s)=curve[key].as_str(){if let Some(j)=points.iter().position(|p|p["id"]==s){ps.insert(j);}}} if let Some(a)=curve["points"].as_array(){for s in a {if let Some(j)=points.iter().position(|p|p["id"]==*s){ps.insert(j);}}}}}
 sk["constraints"].as_array().into_iter().flatten().filter(|c|refs(c).map(|(p,q)|p.iter().any(|i|ps.contains(i))||q.iter().any(|i|cs.contains(i))).unwrap_or(false)).cloned().collect()
}
fn available(sk:&Value,items:&[Value])->Vec<(String,String,Value)> {
 if items.iter().any(|i|i["type"]=="sketch_constraint"){return vec![];}
 let curves=sk["curves"].as_array().cloned().unwrap_or_default();let mut kinds=Vec::new();let mut ids=Vec::new();
 for x in items {let Some(id)=x["id"].as_str() else{return vec![]}; if ids.iter().any(|v: &String|v==id){return vec![];}ids.push(id.to_owned());let k=if x["type"]=="sketch_point" {"point".to_owned()}else{match curves.iter().find(|c|c["id"]==id).and_then(|c|c["type"].as_str()){Some(t)=>t.to_owned(),None=>return vec![]}};kinds.push(k);}
 let n=ids.len();if n==0||n>200{return vec![];}let mut out=Vec::new();let mut push=|a:&str,l:&str,p:Value|out.push((a.into(),l.into(),p));
 if n==1&&kinds[0]=="line"{for (a,l) in [("horizontal","━  Horizontal"),("vertical","┃  Vertical")]{push(a,l,json!({"line":ids[0]}));}}
 if n==2&&kinds.iter().all(|k|k=="point"){for (a,l) in [("horizontal","━  Horizontal"),("vertical","┃  Vertical")]{push(a,l,json!({"points":ids}));}}
 if n==2&&kinds.iter().all(|k|k=="line"){for (a,l) in [("collinear","╱  Collinear"),("perpendicular","⊥  Perpendicular"),("parallel","∥  Parallel")]{push(a,l,json!({"a":ids[0],"b":ids[1]}));}}
 let same=kinds.iter().all(|k|k==&kinds[0]);let round=kinds.iter().all(|k|k=="circle"||k=="arc");
 if n>=2&&((same&&(kinds[0]=="line"||kinds[0]=="ellipse"))||round){let p=if n==2{json!({"a":ids[0],"b":ids[1]})}else{json!({"curves":ids})};push("equal","＝  Equal",p);}
 if n==2 {let p=kinds.iter().filter(|k|*k=="point").count();let line=kinds.iter().filter(|k|*k=="line").count();let r=kinds.iter().filter(|k|*k=="circle"||*k=="arc").count();let pair=json!({"a":ids[0],"b":ids[1]});
 if p==2||line==2||r==2||p==1 {push("coincident","●  Coincident",pair.clone());}
 if p==0&&line<2{push("tangent","◯  Tangent",pair.clone());}
 if r==2||(r==1&&p==1){push("concentric","◎  Concentric",pair.clone());}
 if (line==2)||(p==1&&kinds.iter().any(|k|k=="line"||k=="arc")){push("midpoint","△  Midpoint",pair);}
 }
 push("fix","⌖  Fix / Unfix",json!({"entities":ids}));out
}
fn readable_numbered(kind:&str,id:&str)->String {
 let digit_start=id.char_indices().find(|(_,c)|c.is_ascii_digit()).map(|(i,_)|i);
 if let Some(i)=digit_start {let (prefix,n)=id.split_at(i);if !prefix.is_empty()&&prefix.chars().all(|c|c.is_ascii_alphabetic())&&n.chars().all(|c|c.is_ascii_digit()){return format!("{kind} {n}");}}
 format!("{kind} ({id})")
}
fn entity_label(sk:&Value,item:&Value)->String {
 let id=item["id"].as_str().unwrap_or("?");if item["type"]=="sketch_constraint" {return format!("Constraint {id}");}if id=="origin"{return "Origin".into();}
 let curves=sk["curves"].as_array().cloned().unwrap_or_default();
 let kind_for=|key:&str|curves.iter().find(|c|c["id"]==key).and_then(|c|c["type"].as_str()).map(|t| match t {"line"=>"Line","circle"=>"Circle","arc"=>"Arc","ellipse"=>"Ellipse","spline"=>"Spline","conic"=>"Conic",_=>"Curve"});
 if item["type"]=="sketch_curve" {return readable_numbered(kind_for(id).unwrap_or("Curve"),id);}
 if let Some((base,part))=id.split_once('.') {if let Some(kind)=kind_for(base){let suffix=match part {"start"=>"Start point","end"=>"End point","center"=>"Center point","major"=>"Major-axis point","apex"=>"Apex",_=>"Point"};return format!("{} – {}",readable_numbered(kind,base),suffix);}}
 readable_numbered("Point",id)
}
fn show(sk:&Value,items:&[Value])->Result<usize,PluginError>{let list=rows(sk,items);let token=design_state::get_token()?;let mut cells=Vec::new();for (i,item) in items.iter().enumerate(){let id=item["id"].as_str().unwrap_or("?");let label=entity_label(sk,item);for (key,value) in [("id",id),("label",label.as_str())] {cells.push(Datum{path:format!("/entita/{i}/{key}"),value:Cell::Text(value.into())});}}for (i,c) in list.iter().enumerate(){let raw=c["id"].as_str().unwrap_or("");let rid=json!({"token":token,"sketch":sk["id"],"id":raw,"selection":selection_identity(items)}).to_string();cells.push(Datum{path:format!("/righe/{i}/id"),value:Cell::Text(rid)});for k in ["code","name","expression"] {let val=if k=="code"{raw}else{c[k].as_str().unwrap_or("")};cells.push(Datum{path:format!("/righe/{i}/{k}"),value:Cell::Text(val.into())});}}for (i,(action,label,_)) in available(sk,items).iter().enumerate(){let rid=json!({"token":token,"sketch":sk["id"],"selection":selection_identity(items),"action":action}).to_string();cells.push(Datum{path:format!("/opzioni/{i}/id"),value:Cell::Text(rid)});cells.push(Datum{path:format!("/opzioni/{i}/name"),value:Cell::Text(label.clone())});}ui::clear_data("vincoli")?;ui::set_data("vincoli",&cells)?;Ok(list.len())}
fn selection_identity(items:&[Value])->Value {Value::Array(items.iter().map(|x|json!({"type":x["type"],"id":x["id"],"sketch":x["sketch"]})).collect())}
impl exports::craft::plugin::entry::Guest for Plugin {fn execute(entry:String,params:String)->Result<String,PluginError>{let p:Value=serde_json::from_str(&params).map_err(invalid)?;
 if entry=="sync" { let actual=call("document.revision",json!({}))?; if p["revision"]["document_id"]!=actual["document_id"] || p["revision"]["revision"]!=actual["revision"] {return Ok(json!({"stale":true}).to_string());} let selection=call("selection.get",json!({"detail":true}))?; let items=selection["items"].as_array().cloned().unwrap_or_default(); if p["selection"]!=selection_identity(&items){return Ok(json!({"stale":true}).to_string());} let sid=match selected_sketch(&items){Ok(s)=>s,Err(_)=>{ui::clear_data("vincoli")?;return Ok(json!({"vincoli":0,"cleared":true}).to_string());}}; let sk=call("sketch.inspect",json!({"sketch":sid}))?; if items[0]["type"]=="sketch_constraint" && !sk["constraints"].as_array().into_iter().flatten().any(|c|c["id"]==items[0]["id"]) {ui::clear_data("vincoli")?;return Ok(json!({"vincoli":0,"cleared":true}).to_string());}let n=show(&sk,&items)?;return Ok(json!({"vincoli":n,"selection":selection_identity(&items),"labels":items.iter().map(|item|entity_label(&sk,item)).collect::<Vec<_>>(),"available":available(&sk,&items).iter().map(|(a,_,_)|a).collect::<Vec<_>>()}).to_string()); }
 let(sk,items)=context()?;let sid=sk["id"].as_u64().ok_or_else(||invalid("Sketch unavailable"))?;
 match entry.as_str(){"apply"=>{let row=p["row"].as_str().ok_or_else(||invalid("Select a relation."))?;let g:Value=serde_json::from_str(row).map_err(invalid)?;if g["token"].as_str()!=Some(design_state::get_token()?.as_str())||g["sketch"].as_u64()!=Some(sid)||g["selection"]!=selection_identity(&items){return Err(invalid("The selection changed; wait for the panel to update."));}let act=g["action"].as_str().ok_or_else(||invalid("Invalid relation"))?;let options=available(&sk,&items);let (_,_,args)=options.iter().find(|(a,_,_)|a==act).ok_or_else(||invalid("Relation unavailable for this selection"))?;call(&format!("sketch.constraint.{act}"),args.clone())?;},"refresh"=>{ui::show_panel("vincoli",true)?;},"remove"=>{let row=p["row"].as_str().ok_or_else(||invalid("Select a table row first."))?;let guard:Value=serde_json::from_str(row).map_err(|_|invalid("Outdated row: press Refresh."))?;if guard["token"].as_str()!=Some(design_state::get_token()?.as_str()) || guard["sketch"].as_u64()!=Some(sid) || guard["selection"]!=selection_identity(&items){return Err(invalid("The selection or design changed: press Refresh."));}let id=guard["id"].as_str().ok_or_else(||invalid("Invalid row"))?;if !rows(&sk,&items).iter().any(|c|c["id"]==id){return Err(invalid("The selection or relation changed: press Refresh."));} call("sketch.delete",json!({"sketch":sid,"entities":[id]}))?;},"horizontal"|"vertical"|"parallel"|"perpendicular"|"collinear"|"equal"|"fix"=>{let need=if entry=="horizontal"||entry=="vertical"||entry=="fix"{1}else{2};if items.len()!=need||items.iter().any(|x|x["type"]!="sketch_curve"){return Err(invalid(format!("Select {need} lines from the same sketch.")));}let a=items[0]["id"].as_str().ok_or_else(||invalid("Missing ID"))?;if items.iter().any(|x|!sk["curves"].as_array().unwrap().iter().any(|c|c["id"]==x["id"]&&c["type"]=="line")){return Err(invalid("Lines are required."));}let args=if entry=="fix"{json!({"sketch":sid,"entity":a,"fixed":true})}else if need==1{json!({"sketch":sid,"line":a})}else{json!({"sketch":sid,"a":a,"b":items[1]["id"]})};call(&format!("sketch.constraint.{entry}"),args)?;},_=>return Err(invalid("Unknown command"))};let fresh=call("sketch.inspect",json!({"sketch":sid}))?;let n=show(&fresh,&items)?;Ok(json!({"vincoli":n,"token":design_state::get_token()?}).to_string())}}
impl exports::craft::plugin::ui_provider::Guest for Plugin {fn describe()->Declarations{
 let button=|label:&str,entry:&str,icon:Option<&str>| Node{widget:Widget::Button(ButtonSpec{label:label.into(),entry:entry.into(),icon:icon.map(Into::into)})};
 let column=|key:&str,label:&str|Column{key:key.into(),label:label.into(),unit:None};
 let text=|s:&str|Node{widget:Widget::Text(s.into())};
 let table=|bind:&str,columns:Vec<Column>,select:SelectionMode|Node{widget:Widget::Table(TableSpec{bind:bind.into(),row_id:"id".into(),columns,select,on_select:None,on_edit:None})};
 let nodes=vec![Node{widget:Widget::Group((1..=9).collect())},Node{widget:Widget::Toolbar(vec![ButtonSpec{label:"Refresh".into(),icon:Some("refresh".into()),entry:"refresh".into()}])},text("Selected entities"),table("/entita",vec![column("label","Entity")],SelectionMode::None),text("Existing relations"),table("/righe",vec![column("name","Relation"),column("code","ID"),column("expression","Dimension")],SelectionMode::Single),button("Delete relation","remove",Some("delete")),text("Add relations"),Node{widget:Widget::Table(TableSpec{bind:"/opzioni".into(),row_id:"id".into(),columns:vec![column("name","Available relations")],select:SelectionMode::Single,on_select:Some("apply".into()),on_edit:None})},text("Select a relation to apply it.")];
 Declarations{ui_version:1,panels:vec![PanelSpec{id:"vincoli".into(),title:"PropertyManager".into(),zones:vec![DockZone::Left,DockZone::Right,DockZone::Bottom],layout:Layout{root:0,nodes}}],workspaces:vec![]}}fn on_event(_:UiEvent)->Result<(),PluginError>{Ok(())}fn on_enter(_:String)->Result<(),PluginError>{Ok(())}fn on_exit(_:String)->Result<(),PluginError>{Ok(())}}
export!(Plugin);



