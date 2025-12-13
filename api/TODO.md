| **Component** | **Stateless?** | **Có Arc?**    | **Tạo bao nhiêu lần?**  |
| ------------- | -------------- | -------------- | ----------------------- |
| Config        | global         | Arc<AppConfig> | 1 lần (OnceCell)        |
| State         | global         | Arc<AppState>  | 1 lần (main)            |
| Repo          | stateless      | không Arc      | clone rẻ, tạo thoải mái |
| Service       | stateless      | không Arc      | clone rẻ, tạo thoải mái |
| Handler       | stateless      | chứa ArcState  | 1 instance per server   |
