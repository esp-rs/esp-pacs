#[doc = "Register `SUPERVISOR_PRIV_SEL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SUPERVISOR_PRIV_SEL` writer"]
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
    #[doc = "Bit 0 - Configures the privilege of the core0 supervisor mode .\\\\ 0: same as user_mode \\\\ 1: same as machine_mode \\\\"]
    #[inline(always)]
    pub fn core0_supervisor_priv_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures the privilege of the core0 supervisor mode .\\\\ 0: same as user_mode \\\\ 1: same as machine_mode \\\\"]
    #[inline(always)]
    pub fn core1_supervisor_priv_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Set 1 to lock reg_core0_supervisor_priv_sel configuration"]
    #[inline(always)]
    pub fn core0_supervisor_priv_sel_lock(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Set 1 to lock reg_core1_supervisor_priv_sel configuration"]
    #[inline(always)]
    pub fn core1_supervisor_priv_sel_lock(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures the privilege of the core0 supervisor mode .\\\\ 0: same as user_mode \\\\ 1: same as machine_mode \\\\"]
    #[inline(always)]
    pub fn core0_supervisor_priv_sel(&mut self) -> crate::BitWriter<'_, SUPERVISOR_PRIV_SEL_SPEC> {
        <crate::BitWriter<'_, SUPERVISOR_PRIV_SEL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures the privilege of the core0 supervisor mode .\\\\ 0: same as user_mode \\\\ 1: same as machine_mode \\\\"]
    #[inline(always)]
    pub fn core1_supervisor_priv_sel(&mut self) -> crate::BitWriter<'_, SUPERVISOR_PRIV_SEL_SPEC> {
        <crate::BitWriter<'_, SUPERVISOR_PRIV_SEL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set 1 to lock reg_core0_supervisor_priv_sel configuration"]
    #[inline(always)]
    pub fn core0_supervisor_priv_sel_lock(
        &mut self,
    ) -> crate::BitWriter<'_, SUPERVISOR_PRIV_SEL_SPEC> {
        <crate::BitWriter<'_, SUPERVISOR_PRIV_SEL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Set 1 to lock reg_core1_supervisor_priv_sel configuration"]
    #[inline(always)]
    pub fn core1_supervisor_priv_sel_lock(
        &mut self,
    ) -> crate::BitWriter<'_, SUPERVISOR_PRIV_SEL_SPEC> {
        <crate::BitWriter<'_, SUPERVISOR_PRIV_SEL_SPEC>>::new(self, 3)
    }
}
#[doc = "`SUPERVISOR_PRIV_SEL` register"]
pub struct SUPERVISOR_PRIV_SEL_SPEC;
unsafe impl crate::RegisterSpec for SUPERVISOR_PRIV_SEL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
