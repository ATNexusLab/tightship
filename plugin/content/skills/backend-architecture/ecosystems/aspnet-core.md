# ASP.NET Core

Microsoft starts from [one project with
folders](https://learn.microsoft.com/en-us/dotnet/architecture/modern-web-apps-azure/common-web-application-architectures)
and leaves their names to convention. For a new API it [recommends minimal
APIs](https://learn.microsoft.com/en-us/aspnet/core/fundamentals/apis) over controllers.

## Layered

```text
src/Shop.Api/
  Program.cs                            registers services and maps the endpoints
  appsettings.json
  Endpoints/OrderEndpoints.cs           MapOrderEndpoints(), with a MapGroup
  Services/OrderService.cs              the rules, only when there is one
  Models/
    Order.cs                            entity
    OrderRequest.cs                     record; so is OrderResponse
  Data/
    ShopDbContext.cs
    Migrations/
tests/Shop.Api.Tests/OrderEndpointsTests.cs
```

- **With no rule, the endpoint uses the `DbContext`**, which [already
  is](https://learn.microsoft.com/en-us/dotnet/architecture/microservices/microservice-ddd-cqrs-patterns/infrastructure-persistence-layer-implementation-entity-framework-core)
  a unit of work with repositories. A repository on top of it has [a significant
  cost](https://learn.microsoft.com/en-us/ef/core/testing/choosing-a-testing-strategy).
- **In a project with controllers**, `Controllers/OrdersController.cs` takes the place of `Endpoints/`.
- **By feature** is the alternative when the folders grow: `Features/Orders/` holds its endpoints, request
  types, and rules. The docs [offer
  it](https://learn.microsoft.com/en-us/dotnet/architecture/modern-web-apps-azure/develop-asp-net-core-mvc-apps)
  for large applications.

## Names

- **Folders are plural and in PascalCase, and the namespace follows the folder.** One type per file, with
  its name.
- **Each group of services is registered by [one extension
  method](https://learn.microsoft.com/en-us/aspnet/core/fundamentals/dependency-injection)**, such as
  `AddPayroll()`, which `Program.cs` calls.
- **`IOrderService` with a single `OrderService`** is common in .NET projects and not required. Follow the
  project; a new one registers the class itself until a second implementation or a port asks for the
  interface.
- **Tests are a project of their own**, `<Project>.Tests`.

## A hexagonal module

The .NET form is Clean Architecture, which Microsoft's guide presents as [the same
idea](https://learn.microsoft.com/en-us/dotnet/architecture/modern-web-apps-azure/common-web-application-architectures#clean-architecture)
under a later name.

```text
src/Shop.Api/Payroll/
  Domain/
    Payslip.cs                          plain C#: rules
    IPayslipRepository.cs               port
  Application/ClosePayroll.cs           operation
  Infrastructure/EfPayslipRepository.cs adapter that is driven
  PayrollEndpoints.cs                   adapter that drives
  PayrollServiceCollectionExtensions.cs AddPayroll(): binds the port to the adapter
```

- **The port is bound explicitly**: `services.AddScoped<IPayslipRepository, EfPayslipRepository>()`.
- **When most of the system is hexagonal, the folders become projects**: `Domain`, `Application`,
  `Infrastructure`, and the web one. The compiler then refuses a reference from the domain outwards.
  [eShop](https://github.com/dotnet/eShop) does it in Ordering, and keeps its simple Catalog in one project.
- **The folders inside one project are this skill's adaptation**: no official source shows a single
  hexagonal module.

## Splitting and exposing

- **`internal` hides a type [from other
  projects](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/keywords/internal), never
  from another folder.** Between folders the boundary is a convention, written in the `AGENTS.md`.
- **A new project** is for a boundary the compiler has to guard or a second deployable, never for size
  alone.
