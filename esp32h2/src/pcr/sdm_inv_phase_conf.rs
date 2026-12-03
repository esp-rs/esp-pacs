#[doc = "Register `SDM_INV_PHASE_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SDM_INV_PHASE_CONF` writer"]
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
    #[doc = "Bit 0 - xxxx"]
    #[inline(always)]
    pub fn clk_sdm_inv_phase_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:3 - xxxx"]
    #[inline(always)]
    pub fn clk_sdm_inv_phase_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - xxxx"]
    #[inline(always)]
    pub fn clk_sdm_inv_phase_ena(&mut self) -> crate::BitWriter<'_, SDM_INV_PHASE_CONF_SPEC> {
        <crate::BitWriter<'_, SDM_INV_PHASE_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:3 - xxxx"]
    #[inline(always)]
    pub fn clk_sdm_inv_phase_sel(&mut self) -> crate::FieldWriter<'_, SDM_INV_PHASE_CONF_SPEC, 3> {
        <crate::FieldWriter<'_, SDM_INV_PHASE_CONF_SPEC, 3>>::new(self, 1)
    }
}
#[doc = "`SDM_INV_PHASE_CONF` register"]
pub struct SDM_INV_PHASE_CONF_SPEC;
unsafe impl crate::RegisterSpec for SDM_INV_PHASE_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
