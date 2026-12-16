//! Assets: a template declara chaves e projeta o plano do `html-auy`.

pub use html_auy::asset_plan::{
    AssetKey, AssetMode, AssetOrder, AssetPlan, AssetPlanError, AssetPolicy, CrossOriginMode,
    MediaMode, OpenPlan, ResolvedAsset, ResolvedAssets, SriMode, StrictPlan,
};
pub use html_auy::{Asset, AssetKind, Assets};

use alloc::vec::Vec;

/// Erro de manifesto de assets da template.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AssetManifestError {
    code: &'static str,
    message: &'static str,
    hint: &'static str,
}

impl AssetManifestError {
    const fn missing() -> Self {
        Self {
            code: "asset.missing",
            message: "Chave de asset ausente no manifesto.",
            hint: "Declare a chave em `AssetManifest` antes de usá-la na view.",
        }
    }

    const fn conflict() -> Self {
        Self {
            code: "asset.live",
            message: "A mesma chave aponta para assets diferentes.",
            hint: "Uma chave, um asset: escolha o dono no manifesto.",
        }
    }

    /// Código observável.
    #[must_use]
    pub const fn code(self) -> &'static str {
        self.code
    }

    /// Mensagem sem valor sensível.
    #[must_use]
    pub const fn message(self) -> &'static str {
        self.message
    }

    /// Comando que reproduz.
    #[must_use]
    pub const fn reproduce(self) -> &'static str {
        "cargo test -p template-auy --test assets"
    }

    /// Próximo passo.
    #[must_use]
    pub const fn hint(self) -> &'static str {
        self.hint
    }
}

/// Manifesto fechado `chave → asset`, na ordem de declaração.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AssetManifest {
    entries: Vec<(AssetKey<'static>, Asset)>,
}

impl AssetManifest {
    /// Manifesto vazio.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// Insere um asset; chave repetida com o mesmo asset é idempotente.
    ///
    /// # Errors
    /// `asset.live` quando a chave já aponta para outro asset.
    pub fn insert(
        mut self,
        key: AssetKey<'static>,
        asset: Asset,
    ) -> Result<Self, AssetManifestError> {
        if let Some((_, existing)) = self.entries.iter().find(|(candidate, _)| *candidate == key) {
            return if *existing == asset {
                Ok(self)
            } else {
                Err(AssetManifestError::conflict())
            };
        }
        self.entries.push((key, asset));
        Ok(self)
    }

    /// Asset da chave.
    #[must_use]
    pub fn get(&self, key: AssetKey<'static>) -> Option<Asset> {
        self.entries
            .iter()
            .find(|(candidate, _)| *candidate == key)
            .map(|(_, asset)| *asset)
    }

    /// Posição da chave na ordem do manifesto.
    fn position(&self, key: AssetKey<'static>) -> Option<usize> {
        self.entries
            .iter()
            .position(|(candidate, _)| *candidate == key)
    }

    /// Resolve chaves em um plano estrito, deduplicado e na ordem do manifesto.
    ///
    /// # Errors
    /// `asset.missing` para chave desconhecida; erro estruturado do `AssetPlan` para
    /// asset inválido.
    pub fn plan(
        &self,
        keys: &[AssetKey<'static>],
    ) -> Result<AssetPlan<StrictPlan>, AssetManifestError> {
        let mut ordered: Vec<AssetKey<'static>> = Vec::new();
        for key in keys {
            if !ordered.contains(key) {
                ordered.push(*key);
            }
        }
        ordered.sort_by_key(|key| self.position(*key).unwrap_or(usize::MAX));
        let mut plan = AssetPlan::new();
        for key in ordered {
            let Some(asset) = self.get(key) else {
                return Err(AssetManifestError::missing());
            };
            plan = plan
                .insert_strict(key, asset)
                .map_err(|_| AssetManifestError::missing())?;
        }
        Ok(plan)
    }
}

/// Conjunto global do site mais extras por página; a ordem final é a do manifesto.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SiteAssets {
    global: Vec<AssetKey<'static>>,
}

impl SiteAssets {
    /// Sem assets globais.
    #[must_use]
    pub const fn new() -> Self {
        Self { global: Vec::new() }
    }

    /// Acrescenta um asset global.
    #[must_use]
    pub fn global(mut self, key: AssetKey<'static>) -> Self {
        if !self.global.contains(&key) {
            self.global.push(key);
        }
        self
    }

    /// União determinística de globais + chaves da página.
    #[must_use]
    pub fn page(&self, extra: &[AssetKey<'static>]) -> Vec<AssetKey<'static>> {
        let mut keys = self.global.clone();
        for key in extra {
            if !keys.contains(key) {
                keys.push(*key);
            }
        }
        keys
    }
}
