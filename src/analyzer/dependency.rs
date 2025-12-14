use crate::models::Database;
use std::collections::{HashMap, HashSet};

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct DependencyAnalysis {
    pub dependency_tree: Vec<DependencyLevel>,
    pub circular_dependencies: Vec<CircularDependency>,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct DependencyLevel {
    pub level: usize,
    pub tables: Vec<String>,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct CircularDependency {
    pub tables: Vec<String>,
}

/// Analyze table dependencies and detect circular references
#[allow(dead_code)]
pub fn analyze_dependencies(database: &Database) -> DependencyAnalysis {
    let mut analysis = DependencyAnalysis {
        dependency_tree: Vec::new(),
        circular_dependencies: Vec::new(),
    };

    // Build dependency graph
    let mut dependencies: HashMap<String, HashSet<String>> = HashMap::new();

    for table in &database.tables {
        let table_deps: HashSet<String> = table
            .foreign_keys
            .iter()
            .map(|fk| fk.referenced_table.clone())
            .filter(|ref_table| ref_table != &table.name) // Exclude self-references
            .collect();

        dependencies.insert(table.name.clone(), table_deps);
    }

    // Detect circular dependencies using DFS
    let mut visited = HashSet::new();
    let mut rec_stack = HashSet::new();

    for table_name in dependencies.keys() {
        if !visited.contains(table_name) {
            if let Some(cycle) = detect_cycle(
                table_name,
                &dependencies,
                &mut visited,
                &mut rec_stack,
                &mut Vec::new(),
            ) {
                analysis
                    .circular_dependencies
                    .push(CircularDependency { tables: cycle });
            }
        }
    }

    // Calculate dependency levels (topological sort)
    let levels = calculate_dependency_levels(&dependencies);
    analysis.dependency_tree = levels;

    analysis
}

#[allow(dead_code)]
fn detect_cycle(
    node: &str,
    graph: &HashMap<String, HashSet<String>>,
    visited: &mut HashSet<String>,
    rec_stack: &mut HashSet<String>,
    path: &mut Vec<String>,
) -> Option<Vec<String>> {
    visited.insert(node.to_string());
    rec_stack.insert(node.to_string());
    path.push(node.to_string());

    if let Some(neighbors) = graph.get(node) {
        for neighbor in neighbors {
            if !visited.contains(neighbor) {
                if let Some(cycle) = detect_cycle(neighbor, graph, visited, rec_stack, path) {
                    return Some(cycle);
                }
            } else if rec_stack.contains(neighbor) {
                // Found a cycle
                let cycle_start = path.iter().position(|n| n == neighbor).unwrap();
                return Some(path[cycle_start..].to_vec());
            }
        }
    }

    rec_stack.remove(node);
    path.pop();
    None
}

#[allow(dead_code)]
fn calculate_dependency_levels(
    dependencies: &HashMap<String, HashSet<String>>,
) -> Vec<DependencyLevel> {
    let mut levels = Vec::new();
    let mut assigned: HashSet<String> = HashSet::new();
    let mut current_level = 0;

    while assigned.len() < dependencies.len() {
        let mut current_level_tables = Vec::new();

        for (table, deps) in dependencies {
            if assigned.contains(table) {
                continue;
            }

            // Check if all dependencies are assigned
            let all_deps_assigned = deps
                .iter()
                .all(|dep| assigned.contains(dep) || dep == table);

            if all_deps_assigned {
                current_level_tables.push(table.clone());
            }
        }

        if current_level_tables.is_empty() {
            // Circular dependency, add remaining tables
            for table in dependencies.keys() {
                if !assigned.contains(table) {
                    current_level_tables.push(table.clone());
                }
            }
        }

        for table in &current_level_tables {
            assigned.insert(table.clone());
        }

        if !current_level_tables.is_empty() {
            levels.push(DependencyLevel {
                level: current_level,
                tables: current_level_tables,
            });
            current_level += 1;
        }

        // Safety: prevent infinite loop
        if current_level > dependencies.len() {
            break;
        }
    }

    levels
}
