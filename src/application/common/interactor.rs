use async_trait::async_trait;

#[async_trait]
pub trait Interactor<Input> {
    type Output;
    type Err;

    async fn execute(self, input: Input) -> Result<Self::Output, Self::Err>;
}
