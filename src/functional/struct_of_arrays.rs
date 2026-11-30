//! An abstract syntax tree using SOA.

#[derive(Clone, Copy, Debug)]
pub enum ExprId {
    Variable(VariableId),
    Lambda(LambdaId),
    Application(ApplicationId),
}

#[derive(Clone, Copy, Debug)]
pub struct VariableId(u32);

#[derive(Clone, Copy, Debug)]
pub struct LambdaId(u32);

#[derive(Clone, Copy, Debug)]
pub struct ApplicationId(u32);

#[derive(Debug)]
pub struct ExprSOA {
    variables: Vec<Variable>,
    lambdas: Vec<Lambda>,
    applications: Vec<Application>,
}

#[derive(Clone, Debug)]
pub struct Variable(pub String);

#[derive(Clone, Copy, Debug)]
pub struct Lambda {
    pub variable: VariableId,
    pub body: ExprId,
}

#[derive(Clone, Copy, Debug)]
pub struct Application {
    pub function: ExprId,
    pub argument: ExprId,
}

impl ExprSOA {
    pub fn alloc_variable(&mut self, variable: Variable) -> VariableId {
        let id = self.variables.len() as u32;
        self.variables.push(variable);
        VariableId(id)
    }

    pub fn alloc_lambda(&mut self, lambda: Lambda) -> LambdaId {
        let id = self.lambdas.len() as u32;
        self.lambdas.push(lambda);
        LambdaId(id)
    }

    pub fn alloc_application(&mut self, application: Application) -> ApplicationId {
        let id = self.applications.len() as u32;
        self.applications.push(application);
        ApplicationId(id)
    }

    pub fn get_variable(&self, VariableId(id): VariableId) -> &Variable {
        &self.variables[id as usize]
    }

    pub fn get_lambda(&self, LambdaId(id): LambdaId) -> &Lambda {
        &self.lambdas[id as usize]
    }

    pub fn get_application(&self, ApplicationId(id): ApplicationId) -> &Application {
        &self.applications[id as usize]
    }

    pub fn traverse(&self, expr: ExprId) {
        match expr {
            ExprId::Variable(variable_id) => {
                println!("Variable: {}", self.get_variable(variable_id).0)
            }
            ExprId::Lambda(lambda_id) => {
                let lambda = self.get_lambda(lambda_id);
                println!("Lambda");
                self.traverse(ExprId::Variable(lambda.variable));
                self.traverse(lambda.body);
            }
            ExprId::Application(application_id) => {
                let application = self.get_application(application_id);
                println!("Application");
                self.traverse(application.function);
                self.traverse(application.argument);
            }
        }
    }
}
