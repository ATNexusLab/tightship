# Spring Boot

The docs [require no layout](https://docs.spring.io/spring-boot/reference/using/structuring-your-code.html),
recommend the main class in a root package above the others, and show one package per feature as the typical
layout.

## Layered

```text
src/main/java/com/example/shop/
  ShopApplication.java                  the main class, above every package
  order/
    Order.java                          entity
    OrderController.java
    OrderRequest.java                   record; so is OrderResponse
    OrderService.java                   the rules, only when there is one
    OrderRepository.java                Spring Data interface
  web/ApiExceptionHandler.java          one for the application
src/main/resources/
  application.yml
  db/migration/                         where Flyway looks
src/test/java/com/example/shop/order/OrderControllerTest.java
```

- **With no rule, the controller uses the repository**, as Spring's own
  [petclinic](https://github.com/spring-projects/spring-petclinic) does.
- **A service is a concrete class.** Spring Boot [creates its proxies without an
  interface](https://docs.spring.io/spring-boot/reference/features/aop.html), so an `OrderServiceImpl` alone
  behind `OrderService` adds nothing.
- **A feature that grows gets packages by role inside it**: `order/web`, `order/service`, as in
  [Artemis](https://github.com/ls1intum/Artemis). Packages by layer for the whole application are the
  alternative for a small one.

## Names

- **A package is singular and lowercase**: `order`. A class carries the suffix of its role, one public class
  per file.
- **Configuration sits near what it configures**, in a `@Configuration` class of its own, never in the main
  class.
- **A test has the package of the class it tests**, under `src/test`.
- **In Kotlin**, small related declarations may share a file, and there is no package-private:
  [`internal`](https://kotlinlang.org/docs/visibility-modifiers.html) covers the whole Gradle or Maven
  module.

## A hexagonal module

```text
payroll/
  PayrollApi.java                       what other modules call, only when one does
  domain/
    Payslip.java                        plain Java: rules
    PayslipRepository.java              port
  application/ClosePayroll.java         operation
  infrastructure/
    web/PayrollController.java          adapter that drives
    persistence/
      JpaPayslipRepository.java         adapter that is driven
      PayslipEntity.java                the JPA record
```

- **The port is an interface with no Spring type, and the adapter is a `@Repository` or `@Component` that
  implements it.** The container joins the two by type.
- **The names have no consensus.** Most sources read for this file put the port with the domain and the
  adapters in `infrastructure`; [BuckPal](https://github.com/thombergs/buckpal) uses `adapter/in`,
  `adapter/out`, and `port`.
- **An interface for the operation** exists only when it has more than one implementation.

## Splitting and exposing

- **In a package with no subpackages, package-private hides what is internal.** With subpackages Java
  cannot, and [Spring Modulith](https://docs.spring.io/spring-modulith/reference/fundamentals.html) takes
  the package's root as the public part and checks the rest in a test. Suggest it; the project decides.
- **A second Gradle or Maven module** is for a second deployable or a part that is swapped, never for size
  alone.
