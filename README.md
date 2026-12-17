# VinoGrade API

Backend REST API учебного проекта **VinoGrade**: каталог вин, дегустационные мероприятия по тарифам,
бронирование мест с демонстрационной оплатой, промокоды для входа, QR-коды и оценки вин участниками.

> **Оплата только демонстрационная.** Платёжные шлюзы не подключены, деньги не списываются.
> Принимаются только тестовые номера карт. Сохраняются бренд и последние 4 цифры, полный номер
> и CVV не хранятся и не запрашиваются. Каждый ответ с платежом содержит `"is_real_transaction": false`
> и пояснение `notice`.

## Технологии

- **Laravel for Rust 0.3** (crate `laravel-rust`): маршрутизация, ORM, миграции, валидация,
  аутентификация через request guard, ограничение частоты запросов, тесты.
- **PostgreSQL** (проверено на 17–18).
- **Rust 1.99**, edition 2024.
- `sha2` + `hex` хранят хеши API-токенов, `qrcode` генерирует SVG QR-кодов.
- Docker / Docker Compose для запуска вместе с базой.

## Архитектура

Запрос проходит такие слои:

```
routes/api.rs ─► middleware ─► handler ─► action (бизнес-логика) ─► models ─► PostgreSQL
                   │                         │
                   │                         └─ транзакции и блокировки строк
                   └─ format_api_errors (единый формат ошибок),
                      Authenticate::via::<ApiTokens>, ensure_admin, Throttle
```

| Слой | Где | Что делает |
| --- | --- | --- |
| Routes | `src/routes/api.rs` | Все маршруты `/api/*`, группы auth и admin, rate limiting |
| Middleware | `src/http/middleware/` | `format_api_errors` приводит любые ошибки к `{success:false,message,errors}` и скрывает внутренние детали; `ensure_admin` проверяет роль |
| Guard | `src/http/guards.rs` | `ApiTokens`: Bearer-токен, в БД хранится только SHA-256 |
| Handlers | `src/http/handlers/` | Тонкие обработчики в стиле ресурсов. Операции вне CRUD вынесены в отдельные модули (`event_publications`, `attendances`, `booking cancellations` …) |
| Requests | структуры `#[laravel::input]` / `#[laravel::query]` рядом с обработчиками | Валидация и типизированный разбор входных данных |
| Services | `src/actions/` | Бронирование, демо-оплата, посещение, QR-коды, доступ к оценке, статистика |
| Resources | `src/http/resources/` | JSON-представления: в ответ не попадает ничего лишнего (пароли, токены, полный номер карты) |
| API envelope | `src/http/api.rs` | `{success,data,message}` и пагинация `current_page/per_page/total/last_page` |
| Models | `src/models/` | Модели, enum-статусы и фабрики для тестов |
| Migrations | `database/migrations/` | Схема, ограничения, частичный уникальный индекс, начальные тарифы и роли |
| Seeders | `database/seeders/` | Демо-данные |

### Структура каталогов

```
src/
  actions/              бизнес-логика (services)
    bookings.rs         бронирование, демо-оплата, отмена
    attendance.rs       проверка и погашение промокода
    events.rs           программа, публикация, завершение, отмена
    qr_codes.rs         токены и SVG QR-кодов
    tasting.rs          проверки доступа к оценке и сохранение отзыва
    statistics.rs       статистика пользователя и мероприятия
    catalog.rs          производители, типы, сорта по названию
  config/vinograde.rs   FRONTEND_URL, REVIEW_WINDOW_HOURS
  http/
    api.rs              формат успешных ответов
    guards.rs           аутентификация по Bearer-токену
    middleware/         формат ошибок, проверка роли admin
    resources/          JSON-ресурсы
    handlers/
      auth/             регистрация, вход/выход, текущий пользователь
      profile/          профиль, статистика, избранное, карты, бронирования
      events/           мероприятия, вина, расписание, QR, сканирование
      bookings/         бронирования и отмена
      tasting/          сканирование QR вина и отзывы
      admin/            вина, тарифы, мероприятия, бронирования, промокоды, платежи
  models/               модели и фабрики
  routes/api.rs         маршруты
database/
  migrations/           миграции
  seeders/              демо-данные
docs/openapi.yaml       спецификация OpenAPI 3.1
tests/                  feature-тесты по доменам
```

## Схема базы данных

```
roles(name PK, title)
users(id, role → roles.name, login UQ, email UQ, password[bcrypt], …)
api_tokens(id, user_id → users, token[sha256] UQ, last_used_at)

wineries(id, name UQ, country)    wine_types(id, name UQ)    grape_varieties(id, name UQ)
wines(id, name, description, winery_id, wine_type_id, grape_variety_id, country, region,
      production_year, alcohol_percentage CHECK 0..100, image)
favorites(id, user_id, wine_id, UQ(user_id, wine_id))

event_plans(id, name UQ, wine_count, duration_minutes, program, price)    -- Basic/Standard/Premium
events(id, plan_id, name, description, location, address, event_date, start_time, end_time,
       duration, capacity, available_places CHECK 0..capacity,
       status ∈ draft|published|completed|cancelled, published_at, completed_at, cancelled_at)
event_wines(id, event_id, wine_id, position, note, UQ(event_id, wine_id))
event_schedules(id, event_id, starts_at, title, description)

user_cards(id, user_id, holder_name, brand, last_four CHAR(4), exp_month, exp_year,
           scenario ∈ approve|decline)                       -- без полного номера и CVV
bookings(id, user_id, event_id, status ∈ pending|confirmed|cancelled|attended, amount,
         confirmed_at, cancelled_at, attended_at)
         UNIQUE(user_id, event_id) WHERE status <> 'cancelled'  -- одно активное бронирование
promo_codes(id, booking_id UQ, code UQ, used_at)
payments(id, booking_id, user_id, user_card_id, amount, currency, status ∈ simulated|failed)

event_qr_codes(id, event_id UQ, token UQ)
wine_qr_codes(id, event_id, wine_id, token UQ, UQ(event_id, wine_id))
tasting_reviews(id, user_id, event_id, wine_id, taste/aroma/color CHECK 1..5,
                overall_score NUMERIC(3,2), comment, UQ(user_id, event_id, wine_id))
```

Рейтинги вин **не хранятся**: средние значения (`overall`, `taste`, `aroma`, `color`) и число
отзывов каждый раз считаются агрегатами по `tasting_reviews`.

## Ключевые правила

**Бронирование** (`POST /api/bookings`). Всё выполняется в одной транзакции, строка мероприятия
блокируется (`SELECT … FOR UPDATE`):

1. мероприятие опубликовано (черновик → 404; завершённое или отменённое → 409);
2. есть свободные места (иначе 409);
3. у пользователя нет активного бронирования этого мероприятия (иначе 409; дополнительно
   защищает частичный уникальный индекс);
4. для платного тарифа нужна тестовая карта пользователя (иначе 422);
5. создаётся демо-платёж `simulated` или `failed`;
6. при успехе: `available_places − 1`, уникальный промокод `VG-XXXXXXXXXX`, статус `confirmed`;
7. при отказе тестовой карты: бронирование `cancelled`, место не занято, ответ 422 с данными.

Отмена своего бронирования возвращает место. Бронирование завершённого мероприятия отменить нельзя.

**Тестовые карты:** `4242 4242 4242 4242` (Visa), `5555 5555 5555 4444` (Mastercard),
`2200 0000 0000 0004` (МИР) — оплата проходит; `4000 0000 0000 0002` — оплата отклоняется.

**Посещение.** Администратор проверяет промокод (`/admin/promo-codes/verify`) и подтверждает
посещение (`/admin/bookings/{id}/attendance`). Бронирование получает статус `attended` и
`attended_at`, промокод гасится (`used_at`), повторно он не принимается (409).

**QR-коды.**
- QR мероприятия создаётся при публикации и ведёт на `FRONTEND_URL/events/scan/{token}`.
- QR вина создаётся для каждой пары (мероприятие, вино) при сохранении программы и ведёт на
  `FRONTEND_URL/tasting/{token}`.
- Токены — 48 случайных символов из CSPRNG, без последовательных ID.

**Оценка вина.** Доступна, если: пользователь авторизован; QR существует и относится к программе
мероприятия; мероприятие завершено; бронирование пользователя в статусе `attended`; вино ещё не
оценено им на этом мероприятии; не прошло `REVIEW_WINDOW_HOURS` (по умолчанию 24) часов после
завершения. Общая оценка = (вкус + аромат + цвет) / 3 с округлением до двух знаков:
`5, 4, 5 → 4.67`. Повторную отправку блокирует уникальный индекс (409).

**Безопасность.**
- Пароли хранятся в bcrypt, API-токены — в виде SHA-256.
- У входа ограничение 5 неудачных попыток в минуту на пару email+IP.
- Ограничена частота регистрации, бронирований и отзывов.
- Админские маршруты закрыты ролью `admin`.
- Ошибки 5xx не раскрывают деталей, сообщения «запись не найдена» не раскрывают имён моделей.

## Установка и запуск

### Требования

- Rust 1.99+ (`rustup update`)
- PostgreSQL 15+
- (необязательно) CLI `laravel`; без него используйте `cargo run -- <command>`

### Локально

```bash
cp .env.example .env
cargo run -- key:generate          # записывает APP_KEY в .env
# при необходимости поправьте DATABASE_URL в .env
cargo run -- migrate               # создаёт базу vinograde, если её нет
cargo run -- db:seed               # демо-данные (необязательно)
cargo run -- serve                 # http://localhost:8000
```

Пересоздать базу с демо-данными: `cargo run -- migrate:fresh --seed`.

### Переменные окружения

| Переменная | Пример | Назначение |
| --- | --- | --- |
| `APP_KEY` | `base64:…` | Ключ приложения (`key:generate`) |
| `APP_ENV` / `APP_DEBUG` | `local` / `true` | В продакшене: `production` / `false` |
| `APP_URL` | `http://localhost:8000` | Адрес API (ссылки на карточки вин) |
| `DB_CONNECTION` | `postgres` | Драйвер БД |
| `DATABASE_URL` | `postgres://postgres@127.0.0.1/vinograde` | Подключение к PostgreSQL |
| `FRONTEND_URL` | `http://localhost:5173` | Куда ведут QR-коды |
| `REVIEW_WINDOW_HOURS` | `24` | Сколько часов после завершения можно оценивать вина |
| `BCRYPT_ROUNDS` | `12` | Стоимость хеширования паролей |
| `SERVER_HOST` / `SERVER_PORT` | `0.0.0.0` / `8000` | Адрес сервера (в контейнере) |

### PostgreSQL

```bash
createdb -h 127.0.0.1 -U postgres vinograde   # или позвольте migrate создать базу
psql -h 127.0.0.1 -U postgres vinograde -c '\dt'
```

### Docker Compose

```bash
cp .env.example .env
cargo run -- key:generate          # или впишите APP_KEY вручную
docker compose up --build          # PostgreSQL + API; миграции выполняются при старте
docker compose exec app vinograde-api db:seed --force   # демо-данные
```

API будет доступен на `http://localhost:8000/api`.

### Демо-учётные записи (после `db:seed`)

| Роль | Email | Пароль |
| --- | --- | --- |
| Администратор | `admin@vinograde.test` | `password` |
| Пользователь (есть карта 4242, посещённое мероприятие и отзывы) | `guest@vinograde.test` | `password` |

## Тесты

```bash
cargo test            # все тесты (нужен запущенный PostgreSQL из DATABASE_URL)
cargo test bookings   # по имени
cargo clippy --all-targets
cargo fmt
```

Каждый тест работает в собственной изолированной копии базы. Покрыты:

- регистрация, вход, выход, хеширование пароля, throttling входа, защита маршрутов и ролей;
- профиль, статистика, избранное, тестовые карты (только последние 4 цифры);
- каталог: пагинация, поиск, фильтр по году, сортировка по названию и рейтингу, рейтинги из отзывов;
- тарифы, создание, публикация, завершение, отмена и удаление мероприятий, лимит вин по тарифу;
- бронирование: успех, отказ карты, повторное бронирование, заполненные, завершённые и отменённые
  мероприятия, последнее место, отмена с возвратом места, приватность;
- промокоды: проверка, подтверждение посещения, повторное использование, чужой код;
- QR-коды и оценки: доступ только для attended, только после завершения, окно 24 часа,
  одна оценка на вино, диапазон 1–5, формула общей оценки.

## Маршруты API

Полная спецификация с моделями запросов и ответов: [`docs/openapi.yaml`](docs/openapi.yaml)
(откройте в Swagger UI или в редакторе https://editor.swagger.io). Список маршрутов: `cargo run -- route:list`.

| Метод | Путь | Доступ | Описание |
| --- | --- | --- | --- |
| POST | `/api/auth/register` | все | Регистрация, возвращает токен |
| POST | `/api/auth/login` | все | Вход, возвращает токен |
| POST | `/api/auth/logout` | токен | Отзыв текущего токена |
| GET | `/api/auth/me` | токен | Текущий пользователь |
| GET | `/api/profile` | токен | Профиль, избранное, статистика |
| GET | `/api/profile/statistics` | токен | Статистика |
| GET | `/api/profile/favorites` | токен | Избранное |
| POST/DELETE | `/api/profile/favorites/{wine_id}` | токен | Добавить/удалить из избранного |
| GET/POST | `/api/profile/cards` | токен | Тестовые карты |
| DELETE | `/api/profile/cards/{id}` | токен | Удалить карту |
| GET | `/api/profile/bookings` | токен | Мои бронирования |
| GET | `/api/wines` | все | Каталог: `search`, `year`, `sort=name\|rating`, `direction`, `page`, `per_page` |
| GET | `/api/wines/{id}` | все | Карточка вина с рейтингом |
| GET | `/api/plans` | все | Тарифы |
| GET | `/api/events` | все | Мероприятия: `search`, `from`, `to`, `page`, `per_page` |
| GET | `/api/events/{id}` | все | Мероприятие целиком |
| GET | `/api/events/{id}/wines` | все | Вина мероприятия |
| GET | `/api/events/{id}/schedule` | все | Расписание |
| GET | `/api/events/{id}/qr` | все | QR-код мероприятия |
| GET | `/api/events/scan/{token}` | все | Открыть мероприятие по QR |
| GET | `/api/events/{id}/wines/{wine_id}/qr` | admin | QR-код вина |
| POST | `/api/bookings` | токен | Забронировать |
| GET | `/api/bookings/{id}` | владелец/admin | Бронирование |
| POST | `/api/bookings/{id}/cancel` | владелец | Отменить |
| GET | `/api/tasting/scan/{token}` | токен | Сканирование QR вина |
| GET/POST | `/api/tasting/{token}/review` | токен | Форма оценки / отправка оценки |
| POST | `/api/admin/wines` | admin | Создать вино |
| PUT/DELETE | `/api/admin/wines/{id}` | admin | Изменить/удалить вино |
| GET | `/api/admin/wines/{id}/reviews` | admin | Отзывы о вине |
| GET/POST | `/api/admin/plans` | admin | Тарифы |
| PUT | `/api/admin/plans/{id}` | admin | Изменить цену и характеристики |
| GET/POST | `/api/admin/events` | admin | Мероприятия (включая черновики) / создать |
| GET/PUT/DELETE | `/api/admin/events/{id}` | admin | Просмотр/изменение/удаление черновика |
| POST | `/api/admin/events/{id}/publish` | admin | Опубликовать |
| POST | `/api/admin/events/{id}/complete` | admin | Завершить |
| POST | `/api/admin/events/{id}/cancel` | admin | Отменить |
| GET | `/api/admin/events/{id}/statistics` | admin | Статистика мероприятия |
| GET | `/api/admin/bookings` | admin | Бронирования: `event_id`, `status` |
| POST | `/api/admin/bookings/{id}/attendance` | admin | Подтвердить посещение по промокоду |
| POST | `/api/admin/promo-codes/verify` | admin | Проверить промокод |
| GET | `/api/admin/payments` | admin | Журнал демо-платежей |

### Формат ответов

```json
{ "success": true, "data": { … }, "message": "Request completed successfully." }
```

```json
{ "success": false, "message": "The email field is required.", "errors": { "email": ["The email field is required."] } }
```

```json
{ "success": true, "data": [ … ], "message": "…", "current_page": 1, "per_page": 12, "total": 40, "last_page": 4 }
```

Коды: `200`, `201`, `204`, `400` (неверный запрос), `401` (нет токена), `403` (нет прав или оценка
недоступна), `404`, `409` (конфликт состояния), `422` (валидация или отказ тестовой карты), `429`, `500`.

### Пример сценария

```bash
API=http://localhost:8000/api
TOKEN=$(curl -s -X POST $API/auth/login -H 'Content-Type: application/json' \
  -d '{"email":"guest@vinograde.test","password":"password"}' | jq -r .data.token)

curl -s "$API/events" | jq '.data[] | {id, name, status, price, available_places}'
curl -s -X POST $API/bookings -H "Authorization: Bearer $TOKEN" -H 'Content-Type: application/json' \
  -d '{"event_id": 2, "card_id": 1}' | jq '.data | {status, promo_code, payment_notice}'
```
