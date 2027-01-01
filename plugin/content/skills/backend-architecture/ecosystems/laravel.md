# Laravel

Laravel brings its folders and lets you [organize the rest](https://laravel.com/docs/13.x/structure) as you
like. Keep the folders its `make:` commands use: part of the framework finds classes by them.

## Layered

```text
app/
  Http/
    Controllers/OrderController.php
    Requests/StoreOrderRequest.php      checks the format of the input
    Resources/OrderResource.php         shapes the response
  Models/Order.php                      data, and the rules about one record
  Actions/PlaceOrder.php                one operation, only when it is worth a class
  Policies/OrderPolicy.php              who may do what
  Jobs/SendOrderReceipt.php             work outside the request
  Providers/AppServiceProvider.php
routes/api.php
database/{migrations,factories,seeders}/
tests/Feature/OrderTest.php
```

- **`Http` and `Console` [hold no application
  logic](https://laravel.com/docs/13.x/structure#the-app-directory).** They call the model or the action.
- **A rule about one record stays on the model.** An operation becomes a class in `Actions/` when that makes
  it [easier to reuse or
  test](https://github.com/laravel/boost/blob/main/.ai/laravel/skill/laravel-best-practices/rules/architecture.md),
  says Laravel's own guidance for agents.
- **Real projects split** between `Actions/`, as [monica](https://github.com/monicahq/monica) does, and
  `Services/`, as [koel](https://github.com/koel/koel) does. Follow the one the project has, and never hold
  both.
- **Eloquent is the data access.** Laravel has no `make:repository`, and a repository that only repeats
  Eloquent is not worth it.

## Names

- **Classes are singular with the suffix of their role**: `OrderController`, `StoreOrderRequest`,
  `OrderPolicy`. A model has none, and an action is a verb.
- **`make:` creates the file in its place.** Subfolders by subject are fine inside each folder:
  `Http/Controllers/Api/`.
- **A policy is found by its folder**: `Policies/` sits [at or
  above](https://laravel.com/docs/13.x/authorization#policy-discovery) the folder of the models.
- **Most tests are [feature tests](https://laravel.com/docs/13.x/testing)**, in `tests/Feature`.

## A hexagonal module

```text
app/
  Payroll/
    Domain/Payslip.php                  plain PHP: types, rules
    ClosePayroll.php                    operation
    Contracts/Payslips.php              port: an interface
    EloquentPayslips.php                adapter that is driven
    PayrollServiceProvider.php          binds the port to the adapter
  Http/Controllers/PayrollController.php    adapter that drives
  Models/PayslipRecord.php              the Eloquent record, which only the adapter uses
```

- **The container binds the port**: `$this->app->bind(Payslips::class, EloquentPayslips::class)`, in the
  [provider's `register`](https://laravel.com/docs/13.x/container#binding-interfaces-to-implementations).
  The provider is listed in `bootstrap/providers.php`.
- **Say what is lost before proposing it.** Route model binding, factories, observers, casts, and relations
  work on the Eloquent record, not on the domain object, and the conversion is written by hand.
- **The pure version has no consensus.** A middle way keeps Eloquent and declares contracts only between
  modules and for outside services, as
  [InvoiceShelf](https://github.com/InvoiceShelf/InvoiceShelf/blob/HEAD/docs/architecture/0001-modular-monolith.md)
  decided. Weigh it first.

## Exposing

- **Another module calls the action or the contract, or listens to an event.** Reading through an Eloquent
  relation is normal; writing goes through the module that owns the record.
