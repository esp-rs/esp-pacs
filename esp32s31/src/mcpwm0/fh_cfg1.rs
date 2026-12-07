#[doc = "Register `FH%s_CFG1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FH%s_CFG1` writer"]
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
    #[doc = "Bit 0 - Configures the generation of software one-shot mode action clear. A toggle (software negate its value) triggers a clear for on going one-shot mode action."]
    #[inline(always)]
    pub fn tz_clr_ost(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:2 - Configures the refresh moment selection of cycle-by-cycle mode action.\\\\0: Select nothing, will not refresh\\\\Bit0 is set to 1: TEZ\\\\Bit1 is set to 1: TEP"]
    #[inline(always)]
    pub fn tz_cbcpulse(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 3) as u8)
    }
    #[doc = "Bit 3 - Configures the generation of software cycle-by-cycle mode action. A toggle (software negate its value) triggers a cycle-by-cycle mode action."]
    #[inline(always)]
    pub fn tz_force_cbc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Configures the generation of software one-shot mode action. A toggle (software negate its value) triggers a one-shot mode action."]
    #[inline(always)]
    pub fn tz_force_ost(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures the generation of software one-shot mode action clear. A toggle (software negate its value) triggers a clear for on going one-shot mode action."]
    #[inline(always)]
    pub fn tz_clr_ost(&mut self) -> crate::BitWriter<'_, FH_CFG1_SPEC> {
        <crate::BitWriter<'_, FH_CFG1_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:2 - Configures the refresh moment selection of cycle-by-cycle mode action.\\\\0: Select nothing, will not refresh\\\\Bit0 is set to 1: TEZ\\\\Bit1 is set to 1: TEP"]
    #[inline(always)]
    pub fn tz_cbcpulse(&mut self) -> crate::FieldWriter<'_, FH_CFG1_SPEC, 2> {
        <crate::FieldWriter<'_, FH_CFG1_SPEC, 2>>::new(self, 1)
    }
    #[doc = "Bit 3 - Configures the generation of software cycle-by-cycle mode action. A toggle (software negate its value) triggers a cycle-by-cycle mode action."]
    #[inline(always)]
    pub fn tz_force_cbc(&mut self) -> crate::BitWriter<'_, FH_CFG1_SPEC> {
        <crate::BitWriter<'_, FH_CFG1_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configures the generation of software one-shot mode action. A toggle (software negate its value) triggers a one-shot mode action."]
    #[inline(always)]
    pub fn tz_force_ost(&mut self) -> crate::BitWriter<'_, FH_CFG1_SPEC> {
        <crate::BitWriter<'_, FH_CFG1_SPEC>>::new(self, 4)
    }
}
#[doc = "`FH%s_CFG1` register"]
pub struct FH_CFG1_SPEC;
unsafe impl crate::RegisterSpec for FH_CFG1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
