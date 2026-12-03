#[doc = "Register `AF_ENV_USER_TH_LUM` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AF_ENV_USER_TH_LUM` writer"]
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
    #[doc = "Bits 0:29 - this field configures user setup env detect lum threshold"]
    #[inline(always)]
    pub fn af_env_user_threshold_lum(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x3fff_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:29 - this field configures user setup env detect lum threshold"]
    #[inline(always)]
    pub fn af_env_user_threshold_lum(
        &mut self,
    ) -> crate::FieldWriter<'_, AF_ENV_USER_TH_LUM_SPEC, 30, u32> {
        <crate::FieldWriter<'_, AF_ENV_USER_TH_LUM_SPEC, 30, u32>>::new(self, 0)
    }
}
#[doc = "`AF_ENV_USER_TH_LUM` register"]
pub struct AF_ENV_USER_TH_LUM_SPEC;
unsafe impl crate::RegisterSpec for AF_ENV_USER_TH_LUM_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
