-- 用户表（如果需要多用户支持）
CREATE TABLE users (
    id SERIAL PRIMARY KEY,
    username VARCHAR(50) UNIQUE NOT NULL,
    email VARCHAR(100) UNIQUE,
    password_hash VARCHAR(255) NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
);

-- 训练记录表
CREATE TABLE fitness_records (
    id BIGSERIAL PRIMARY KEY,
    user_id INTEGER REFERENCES users(id) ON DELETE CASCADE,
    date DATE NOT NULL,
    exercise VARCHAR(100) NOT NULL,
    set_number INTEGER NOT NULL,
    reps INTEGER NOT NULL,
    weight DECIMAL(6, 2),  -- 支持小数，如 60.5kg
    notes TEXT,
    timestamp TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP,
    
    -- 确保同一天、同一项目、同一组号不重复
    CONSTRAINT unique_exercise_set UNIQUE (user_id, date, exercise, set_number)
);

-- 常用训练项目表（可选，用于快速选择）
CREATE TABLE common_exercises (
    id SERIAL PRIMARY KEY,
    user_id INTEGER REFERENCES users(id) ON DELETE CASCADE,
    exercise_name VARCHAR(100) NOT NULL,
    category VARCHAR(50),  -- 例如：胸部、背部、腿部等
    is_default BOOLEAN DEFAULT FALSE,  -- 是否为系统默认项目
    usage_count INTEGER DEFAULT 0,  -- 使用次数，用于排序
    last_used_at TIMESTAMP WITH TIME ZONE,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP,
    
    CONSTRAINT unique_user_exercise UNIQUE (user_id, exercise_name)
);

-- 创建索引以提高查询性能
CREATE INDEX idx_fitness_records_user_date ON fitness_records(user_id, date DESC);
CREATE INDEX idx_fitness_records_user_exercise ON fitness_records(user_id, exercise);
CREATE INDEX idx_fitness_records_timestamp ON fitness_records(timestamp DESC);
CREATE INDEX idx_common_exercises_user ON common_exercises(user_id, usage_count DESC);

-- 创建更新时间触发器函数
CREATE OR REPLACE FUNCTION update_updated_at_column()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = CURRENT_TIMESTAMP;
    RETURN NEW;
END;
$$ language 'plpgsql';

-- 为 users 表添加自动更新触发器
CREATE TRIGGER update_users_updated_at BEFORE UPDATE ON users
FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

-- 插入一些默认的常用训练项目
INSERT INTO common_exercises (user_id, exercise_name, category, is_default) VALUES
(NULL, '深蹲', '腿部', TRUE),
(NULL, '卧推', '胸部', TRUE),
(NULL, '硬拉', '背部', TRUE),
(NULL, '引体向上', '背部', TRUE),
(NULL, '俯卧撑', '胸部', TRUE),
(NULL, '杠铃划船', '背部', TRUE),
(NULL, '肩推', '肩部', TRUE),
(NULL, '二头弯举', '手臂', TRUE),
(NULL, '三头下压', '手臂', TRUE),
(NULL, '腿举', '腿部', TRUE),
(NULL, '平板支撑', '核心', TRUE),
(NULL, '跑步', '有氧', TRUE);

-- 创建视图：每日训练统计
CREATE VIEW daily_stats AS
SELECT 
    user_id,
    date,
    COUNT(DISTINCT exercise) as exercise_count,
    COUNT(*) as total_sets,
    SUM(reps) as total_reps,
    SUM(CASE WHEN weight IS NOT NULL THEN weight * reps ELSE 0 END) as total_volume
FROM fitness_records
GROUP BY user_id, date;

-- 创建视图：项目个人最佳记录
CREATE VIEW personal_bests AS
SELECT DISTINCT ON (user_id, exercise)
    user_id,
    exercise,
    date,
    MAX(weight) OVER (PARTITION BY user_id, exercise) as max_weight,
    MAX(reps) OVER (PARTITION BY user_id, exercise) as max_reps,
    MAX(weight * reps) OVER (PARTITION BY user_id, exercise) as max_volume
FROM fitness_records
WHERE weight IS NOT NULL
ORDER BY user_id, exercise, weight DESC, reps DESC;

-- 添加注释
COMMENT ON TABLE users IS '用户表';
COMMENT ON TABLE fitness_records IS '健身训练记录表';
COMMENT ON TABLE common_exercises IS '常用训练项目表';
COMMENT ON COLUMN fitness_records.set_number IS '第几组';
COMMENT ON COLUMN fitness_records.reps IS '完成次数';
COMMENT ON COLUMN fitness_records.weight IS '重量(kg)';
COMMENT ON COLUMN fitness_records.timestamp IS '记录时间';