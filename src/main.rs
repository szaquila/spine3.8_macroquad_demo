use std::{collections::HashMap, fs, sync::Arc};

use macroquad::{models::Vertex, prelude::*};
use rusty_spine::{controller::SkeletonController, extension::set_create_texture_cb, AnimationStateData, Atlas, SkeletonJson};

fn window_conf() -> Conf {
	Conf {
		window_title: "Spine Animation Player".to_owned(),
		window_width: 1920,
		window_height: 1080,
		high_dpi: true,
		..Default::default()
	}
}

#[macroquad::main(window_conf)]
async fn main() {
	macroquad::file::set_pc_assets_folder("assets");
	if let Ok(font) = load_ttf_font("fonts/hei.TTF").await {
		set_default_font(font);
	}

	// 设置纹理创建回调
	set_create_texture_cb(|atlas_page, path| {
		println!("Texture needed: {}", path);
		// 存储路径信息，稍后加载
		atlas_page.renderer_object().set(path.to_string());
	});

	// 扫描spine动画目录
	let spine_directories = scan_spine_directories("assets");
	println!("找到的spine目录: {:?}", spine_directories);

	// 默认加载spineboy动画
	let mut atlas_path = "assets/spineboy/export/spineboy-pma.atlas".to_string();
	let mut json_path = "assets/spineboy/export/spineboy-pro.json".to_string();

	// 如果有其他spine目录，使用第一个
	if let Some(first_dir) = spine_directories.first() {
		println!("尝试加载目录: {}", first_dir);
		if let Some((first_atlas, first_json)) = get_spine_file_paths(first_dir) {
			atlas_path = first_atlas;
			json_path = first_json;
			println!("成功获取文件路径: atlas={}, json={}", atlas_path, json_path);
		} else {
			println!("无法获取文件路径");
		}
	}

	// 添加调试信息，查看所有找到的目录及其文件路径
	for dir in &spine_directories {
		println!("检查目录: {}", dir);
		if let Some((atlas, json)) = get_spine_file_paths(dir) {
			println!("目录 {} 的文件路径: atlas={}, json={}", dir, atlas, json);
		} else {
			println!("目录 {} 无法获取文件路径", dir);
		}
	}

	// 扫描所有可用的动画
	let mut animations = scan_spine_animations(&json_path);
	let mut selected_animation: Option<String> = None;

	// 扫描所有可用的皮肤
	let mut skins = scan_spine_skins(&json_path);
	let mut selected_skin: Option<String> = None;

	println!("Loading atlas from: {}", atlas_path);
	let atlas = Arc::new(Atlas::new_from_file(&atlas_path).unwrap_or_else(|e| {
		panic!("Failed to load atlas from {}: {}", atlas_path, e);
	}));

	println!("Loading skeleton from: {}", json_path);
	let skeleton_data = Arc::new(SkeletonJson::new(atlas).read_skeleton_data_file(&json_path).unwrap_or_else(|e| {
		panic!("Failed to load skeleton from {}: {}", json_path, e);
	}));

	let animation_state_data = Arc::new(AnimationStateData::new(skeleton_data.clone()));
	let mut controller = SkeletonController::new(skeleton_data, animation_state_data);

	// 纹理缓存
	let mut texture_cache: HashMap<String, Texture2D> = HashMap::new();

	// 设置默认动画（如果有的话）
	if !animations.is_empty() {
		selected_animation = Some(animations[0].clone());
		if let Some(anim_name) = &selected_animation {
			controller.animation_state.set_animation_by_name(0, anim_name, true).unwrap();
		}
	}

	// 设置默认皮肤（如果有的话）
	if !skins.is_empty() {
		selected_skin = Some(skins[0].clone());
		if let Some(skin_name) = &selected_skin {
			controller
				.skeleton
				.set_skin_by_name(skin_name)
				.unwrap_or_else(|_| panic!("failed to set skin: {}", skin_name));
		}
	}

	loop {
		clear_background(BLACK);

		// 扫描spine动画目录
		let spine_directories = scan_spine_directories("assets");

		// 绘制顶部UI高度
		let top_ui_height = 40.0;

		// 绘制左侧目录列表UI
		let left_ui_width = 200.0;
		let button_height = 30.0;
		let button_spacing = 5.0;

		// 绘制左侧目录列表背景
		draw_rectangle(0.0, top_ui_height, left_ui_width, screen_height() - top_ui_height, Color::new(0.1, 0.1, 0.1, 0.8));
		draw_text("目录列表", 10.0, top_ui_height + 30.0, 20.0, WHITE);

		// 绘制目录列表按钮
		for (i, dir) in spine_directories.iter().enumerate() {
			let x = 10.0;
			let y = top_ui_height + 60.0 + i as f32 * (button_height + button_spacing);

			// 检查鼠标点击
			if is_mouse_button_pressed(MouseButton::Left) {
				let mouse_pos = mouse_position();
				if mouse_pos.0 > x && mouse_pos.0 < x + left_ui_width - 20.0 && mouse_pos.1 > y && mouse_pos.1 < y + button_height {
					// 重新加载spine动画数据
					println!("点击了目录按钮: {}", dir);
					if let Some((new_atlas_path, new_json_path)) = get_spine_file_paths(dir) {
						println!("获取到文件路径: atlas={}, json={}", new_atlas_path, new_json_path);
						// 重新加载spine数据
						if let Ok(new_atlas) = Atlas::new_from_file(&new_atlas_path) {
							let new_atlas = Arc::new(new_atlas);
							if let Ok(new_skeleton_data) = SkeletonJson::new(new_atlas.clone()).read_skeleton_data_file(&new_json_path) {
								let new_skeleton_data = Arc::new(new_skeleton_data);
								let new_animation_state_data = Arc::new(AnimationStateData::new(new_skeleton_data.clone()));
								controller = SkeletonController::new(new_skeleton_data, new_animation_state_data);

								// 重新扫描动画列表
								animations = scan_spine_animations(&new_json_path);

								// 重新扫描皮肤列表
								skins = scan_spine_skins(&new_json_path);

								// 清空纹理缓存
								texture_cache.clear();

								// 如果是哥布林动画，设置skin
								if dir == "goblins" {
									controller
										.skeleton
										.set_skin_by_name("goblin")
										.unwrap_or_else(|_| panic!("failed to set skin: goblin"));
								}

								// 设置默认动画
								if !animations.is_empty() {
									selected_animation = Some(animations[0].clone());
									if let Some(anim_name) = &selected_animation {
										controller.animation_state.set_animation_by_name(0, anim_name, true).unwrap();
									}
								}
							} else {
								println!("加载skeleton数据失败: {}", new_json_path);
							}
						} else {
							println!("加载atlas文件失败: {}", new_atlas_path);
						}
					} else {
						println!("无法获取 {} 目录的文件路径", dir);
					}
				}
			}

			draw_rectangle(x, y, left_ui_width - 20.0, button_height, Color::new(0.2, 0.2, 0.2, 1.0));
			draw_text(dir, x + 10.0, y + 20.0, 16.0, WHITE);
		}

		// 绘制右侧动画列表UI
		let right_ui_x = screen_width() - 200.0;
		let ui_width = 200.0;
		let ui_height = screen_height() - top_ui_height;
		draw_rectangle(right_ui_x, top_ui_height, ui_width, ui_height, Color::new(0.1, 0.1, 0.1, 0.8));

		// 标题
		draw_text("动画列表", right_ui_x + 20.0, top_ui_height + 30.0, 20.0, WHITE);

		// 动画列表按钮
		for (i, anim) in animations.iter().enumerate() {
			let x = right_ui_x + 10.0;
			let y = top_ui_height + 60.0 + i as f32 * 30.0;
			let is_selected = selected_animation.as_ref() == Some(anim);

			// 按钮背景颜色
			let button_color = if is_selected {
				Color::new(0.3, 0.5, 0.8, 1.0)
			} else {
				Color::new(0.2, 0.2, 0.2, 1.0)
			};

			// 检查鼠标点击
			if is_mouse_button_pressed(MouseButton::Left) {
				let mouse_pos = mouse_position();
				if mouse_pos.0 > right_ui_x && mouse_pos.0 < right_ui_x + ui_width && mouse_pos.1 > y && mouse_pos.1 < y + 25.0 {
					// 点击处理
					selected_animation = Some(anim.clone());
					if let Some(anim_name) = &selected_animation {
            controller.animation_state.clear_tracks(); // 清除当前动画
						controller.skeleton.set_to_setup_pose(); // 重要：先重置姿态
						controller.animation_state.set_animation_by_name(0, anim_name, true).unwrap();
					}
				}
			}

			draw_rectangle(x, y, ui_width - 20.0, 25.0, button_color);
			draw_text(anim, x + 10.0, y + 18.0, 16.0, WHITE);
		}

		// 皮肤列表标题
		let skin_list_start_y = top_ui_height + 60.0 + animations.len() as f32 * 30.0 + 20.0;
		draw_text("皮肤列表", right_ui_x + 20.0, skin_list_start_y, 20.0, WHITE);

		// 皮肤列表按钮
		for (i, skin) in skins.iter().enumerate() {
			let x = right_ui_x + 10.0;
			let y = skin_list_start_y + 30.0 + i as f32 * 30.0;
			let is_selected = selected_skin.as_ref() == Some(skin);

			// 按钮背景颜色
			let button_color = if is_selected {
				Color::new(0.3, 0.5, 0.8, 1.0)
			} else {
				Color::new(0.2, 0.2, 0.2, 1.0)
			};

			// 检查鼠标点击
			if is_mouse_button_pressed(MouseButton::Left) {
				let mouse_pos = mouse_position();
				if mouse_pos.0 > right_ui_x && mouse_pos.0 < right_ui_x + ui_width && mouse_pos.1 > y && mouse_pos.1 < y + 25.0 {
					// 点击处理
					selected_skin = Some(skin.clone());
					if let Some(skin_name) = &selected_skin {
						controller
							.skeleton
							.set_skin_by_name(skin_name)
							.unwrap_or_else(|_| panic!("failed to set skin: {}", skin_name));
					}
				}
			}

			draw_rectangle(x, y, ui_width - 20.0, 25.0, button_color);
			draw_text(skin, x + 10.0, y + 18.0, 16.0, WHITE);
		}

		// 更新spine动画
		controller.update(get_frame_time());

		// 获取渲染数据
		let renderables = controller.renderables();
		// 调试信息：显示当前动画状态和渲染数据
		if let Some(anim_name) = &selected_animation {
			draw_text(&format!("当前动画: {}", anim_name), 250.0, 100.0, 20.0, WHITE);
		}
		draw_text(&format!("渲染对象数量: {}", renderables.len()), 250.0, 130.0, 16.0, WHITE);
		draw_text("动画渲染中...", 250.0, 160.0, 16.0, GREEN);

		// 使用纹理渲染spine动画
		for renderable in renderables {
			// 检查并加载纹理
			if let Some(attachment_renderer_object) = renderable.attachment_renderer_object {
				let path_ptr = attachment_renderer_object as *const String;
				let path = unsafe { &*path_ptr };

				if !texture_cache.contains_key(path) {
					match load_texture(path.replace("assets/", "").as_str()).await {
						Ok(texture) => {
							println!("成功加载纹理: {}, 尺寸: {}x{}", path, texture.width(), texture.height());
							texture_cache.insert(path.clone(), texture);
						}
						Err(e) => {
							println!("加载纹理失败: {}, 错误: {}", path, e);
							continue;
						}
					}
				}

				if let Some(texture) = texture_cache.get(path) {
					// println!("渲染纹理: {}, 纹理尺寸: {}x{}", path, texture.width(), texture.height());
					// 为每个renderable创建临时网格
					let mut mesh = Mesh {
						vertices: Vec::new(),
						indices: Vec::new(),
						texture: None,
					};

					// 添加顶点数据（使用Vertex结构体）
					for i in 0..renderable.vertices.len() {
						mesh.vertices.push(Vertex {
							position: Vec3::new(
								renderable.vertices[i][0] + screen_width() / 2.0,
								-renderable.vertices[i][1] + screen_height() / 2.0 + 400.0,
								0.0,
							),
							uv: Vec2::new(renderable.uvs[i][0], renderable.uvs[i][1]),
							color: WHITE.into(),
							normal: Vec4::ZERO,
						});
					}

					// 添加索引数据
					mesh.indices = renderable.indices.iter().map(|&idx| idx as u16).collect();
					// println!("网格数据 - 顶点数: {}, 索引数: {}", mesh.vertices.len(), mesh.indices.len());

					// 设置纹理
					mesh.texture = Some(texture.clone());

					// 绘制网格
					draw_mesh(&mesh);
				}
			} else {
				// 没有纹理时绘制白色三角形
				for i in (0..renderable.indices.len()).step_by(3) {
					let idx1 = renderable.indices[i] as usize;
					let idx2 = renderable.indices[i + 1] as usize;
					let idx3 = renderable.indices[i + 2] as usize;

					let v1 = &renderable.vertices[idx1];
					let v2 = &renderable.vertices[idx2];
					let v3 = &renderable.vertices[idx3];

					draw_triangle(Vec2::new(v1[0], v1[1]), Vec2::new(v2[0], v2[1]), Vec2::new(v3[0], v3[1]), WHITE);
				}
			}
		}

		// 显示FPS
		draw_text(&format!("FPS: {}", get_fps()), 20.0, 20.0, 30.0, WHITE);

		next_frame().await;
	}
}

// 扫描assets目录下的所有spine动画目录
fn scan_spine_directories(assets_path: &str) -> Vec<String> {
	let mut directories = Vec::new();

	if let Ok(entries) = fs::read_dir(assets_path) {
		for entry in entries.filter_map(Result::ok) {
			let path = entry.path();

			// 检查是否为目录
			if path.is_dir() {
				let dir_name = path.file_name().unwrap_or_default().to_string_lossy().to_string();

				// 检查目录中是否包含spine相关文件
				let has_spine_files = path.read_dir().map_or(false, |mut dir| {
					dir.any(|entry| {
						entry.map_or(false, |e| {
							let path = e.path();
							// 检查文件扩展名是否为spine支持的格式
							if let Some(ext) = path.extension() {
								let ext_str = ext.to_string_lossy().to_lowercase();
								if ext_str == "spine" || ext_str == "skel" || ext_str == "json" || ext_str == "atlas" {
									return true;
								}
							}
							// 检查文件名是否包含spine相关关键词
							if let Some(file_name) = path.file_name() {
								let name_str = file_name.to_string_lossy().to_lowercase();
								if name_str.contains("spine") || name_str.contains("skeleton") {
									return true;
								}
							}
							false
						})
					})
				});

				if has_spine_files {
					directories.push(dir_name);
				}
			}
		}
	}

	directories.sort();
	directories
}

// 获取指定spine目录的正确文件路径
fn get_spine_file_paths(dir_name: &str) -> Option<(String, String)> {
	let base_path = format!("assets/{}", dir_name);
	let mut export_path = format!("{}/export", base_path);
	println!("检查目录: {}, 初始export路径: {}", dir_name, export_path);

	// 检查是否存在export目录
	if std::fs::metadata(&export_path).is_ok() {
		export_path = format!("{}/export/", base_path);
		println!("找到export目录，更新路径为: {}", export_path);
	} else {
		export_path = format!("{}/", base_path);
		println!("未找到export目录，使用基础路径: {}", export_path);
	}
	let mut json_file = "".to_string();
	let mut atlas_file = "".to_string();
	// 查找带-pro.json后缀的文件, 跟目录名不一定有关系
	// 没有再查找带-ess.json后缀的文件
	// 最后查找.json文件
	let json_suffixes = ["-pro.json", "-ess.json", ".json"];
	for suffix in &json_suffixes {
		if let Ok(entries) = fs::read_dir(&export_path) {
			println!("在目录 {} 中查找json文件，后缀: {}", export_path, suffix);
			for entry in entries.filter_map(Result::ok).filter(|e| e.file_name().to_string_lossy().ends_with(suffix)) {
				let path = entry.path();
				println!("检查文件: {:?}", path);
				if path.is_file() {
					json_file = path.to_string_lossy().to_string();
					println!("找到json文件: {}", json_file);
					break;
				}
			}
		}
		if !json_file.is_empty() {
			break;
		}
	}
	let atlas_suffixes = ["-pro.atlas", "-pma.atlas", "-ess.atlas", ".atlas"];
	for suffix in &atlas_suffixes {
		if let Ok(entries) = fs::read_dir(&export_path) {
			println!("在目录 {} 中查找atlas文件，后缀: {}", export_path, suffix);
			for entry in entries.filter_map(Result::ok).filter(|e| e.file_name().to_string_lossy().ends_with(suffix)) {
				let path = entry.path();
				println!("检查文件: {:?}", path);
				if path.is_file() {
					atlas_file = path.to_string_lossy().to_string();
					println!("找到atlas文件: {}", atlas_file);
					break;
				}
			}
		}
		if !atlas_file.is_empty() {
			break;
		}
	}
	println!("目录 {} 最终结果: json_file={}, atlas_file={}", dir_name, json_file, atlas_file);
	if !json_file.is_empty() && !atlas_file.is_empty() {
		return Some((atlas_file, json_file));
	}

	None
}

// 扫描指定spine动画目录下的所有动画
fn scan_spine_animations(json_path: &str) -> Vec<String> {
	// 提取animations节点下的所有动画名称
	let mut animations = Vec::new();
	// 从JSON文件中读取实际的动画名称
	if let Ok(json_content) = std::fs::read_to_string(json_path) {
		// 解析JSON文件获取animations节点
		if let Ok(json) = serde_json::from_str::<serde_json::Value>(json_content.as_str()) {
			if let Some(animations_obj) = json.get("animations") {
				if let serde_json::Value::Object(anim_map) = animations_obj {
					for anim_name in anim_map.keys() {
						animations.push(anim_name.clone());
					}
				}
			}
		}
	}

	// 如果没有找到动画，使用默认列表
	if animations.is_empty() {
		animations = vec![
			"walk".to_string(),
			"run".to_string(),
			"jump".to_string(),
			"idle".to_string(),
			"shoot".to_string(),
		];
	}

	animations.sort();
	animations
}

// 扫描指定spine动画目录下的所有皮肤
fn scan_spine_skins(json_path: &str) -> Vec<String> {
	// 提取skins节点下的所有皮肤名称
	let mut skins = Vec::new();
	// 从JSON文件中读取实际的皮肤名称
	if let Ok(json_content) = std::fs::read_to_string(json_path) {
		// 解析JSON文件获取skins节点
		if let Ok(json) = serde_json::from_str::<serde_json::Value>(json_content.as_str()) {
			if let Some(skins_array) = json.get("skins") {
				if let serde_json::Value::Array(skins_vec) = skins_array {
					for skin_obj in skins_vec {
						if let Some(skin_name) = skin_obj.get("name") {
							if let Some(name_str) = skin_name.as_str() {
								skins.push(name_str.to_string());
							}
						}
					}
				}
			}
		}
	}

	// 如果没有找到皮肤，使用默认列表
	if skins.is_empty() {
		skins = vec!["default".to_string()];
	}

	skins.sort();
	skins
}

