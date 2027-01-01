# Django

Django brings its structure: a project of apps, each with the files `startapp` creates. Keep it. With an
API, Django REST Framework [adds
`serializers.py`](https://www.django-rest-framework.org/tutorial/quickstart/).

## Layered

```text
manage.py
config/                       the project: settings, urls, asgi, wsgi
orders/                       one app per feature
  apps.py
  models.py                   data, and the rules about one record
  services.py                 rules that cross models or call the outside, only when there is one
  views.py
  serializers.py
  permissions.py              only when there is one
  urls.py
  admin.py
  tasks.py                    background tasks, only when there is one
  migrations/
  tests/
    test_models.py
    test_views.py
```

- **A rule about one record is a method of the model**, and a query over the table goes on its manager or
  queryset. The docs ask the model to [hold the domain
  logic](https://docs.djangoproject.com/en/stable/misc/design-philosophies/#include-all-relevant-domain-logic).
- **The docs leave open where an operation over several models goes, and the guides split.**
  [HackSoft](https://github.com/HackSoftware/Django-Styleguide) puts it in `services.py`, and [James
  Bennett](https://www.b-list.org/weblog/2020/mar/16/no-service/) keeps it on models and managers. Recommend
  `services.py` for that case alone.
- **The ORM is the data access.** A repository layer is not Django practice.

## Names

- **The generated names stay**: `models.py`, `views.py`, `admin.py`. The project folder has the name
  `startproject` was given.
- **An app is named by its feature**, in the plural when it is a collection: `orders`.
- **`models.py` becomes a `models/` package** [when it holds
  many](https://docs.djangoproject.com/en/stable/topics/db/models/#organizing-models-in-a-package), and its
  `__init__.py` imports each model. `views.py` and `tests.py` split the same way.

## A hexagonal module

```text
payroll/
  apps.py  models.py  admin.py  migrations/      where Django looks for them
  domain.py                   plain Python: types, rules, errors
  operations.py               the use cases, which receive the ports
  ports.py                    Protocol classes
  django_payslips.py          adapter that is driven: ORM records to domain and back
  views.py  serializers.py  urls.py              adapter that drives
  wiring.py                   functions that build each operation with its adapters
```

- **Say what is lost before proposing it.** The model and the domain stop being one object, so the project
  [translates by hand](https://www.cosmicpython.com/book/appendix_django.html) between them. The admin
  writes without passing through the rules, so its models are read-only there. `ModelSerializer` and
  `ModelForm` no longer reach the rules.
- **It has no consensus and few examples.** Before it, try a port only for the outside service, with the
  rules still on the model.

## Exposing

- **A relation to another app's model is normal**, and Django [supports
  it](https://docs.djangoproject.com/en/stable/topics/db/models/#models-across-files). Writing goes through
  the methods or services of the app that owns it.
- **A large system may require a facade**:
  [PostHog](https://github.com/PostHog/posthog/blob/master/products/architecture.md) lets one product import
  only the `facade/` of another.
