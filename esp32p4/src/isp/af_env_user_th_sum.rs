#[doc = "Register `AF_ENV_USER_TH_SUM` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AF_ENV_USER_TH_SUM` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:31 - this field configures user setup env detect sum threshold"]
    #[inline(always)]
    pub fn af_env_user_threshold_sum(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31 - this field configures user setup env detect sum threshold"]
    #[inline(always)]
    pub fn af_env_user_threshold_sum(
        &mut self,
    ) -> crate::FieldWriter<'_, AF_ENV_USER_TH_SUM_SPEC, 32, u32> {
        <crate::FieldWriter<'_, AF_ENV_USER_TH_SUM_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`AF_ENV_USER_TH_SUM` register"]
pub struct AF_ENV_USER_TH_SUM_SPEC;
unsafe impl crate::RegisterSpec for AF_ENV_USER_TH_SUM_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
