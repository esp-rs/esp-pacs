#[doc = "Register `LP_TCM_ROM_RDN_ECO_CS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LP_TCM_ROM_RDN_ECO_CS` writer"]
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
    #[doc = "Bit 0 - need_des"]
    #[inline(always)]
    pub fn lp_tcm_rom_rdn_eco_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn lp_tcm_rom_rdn_eco_result(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - need_des"]
    #[inline(always)]
    pub fn lp_tcm_rom_rdn_eco_en(&mut self) -> crate::BitWriter<'_, LP_TCM_ROM_RDN_ECO_CS_SPEC> {
        <crate::BitWriter<'_, LP_TCM_ROM_RDN_ECO_CS_SPEC>>::new(self, 0)
    }
}
#[doc = "`LP_TCM_ROM_RDN_ECO_CS` register"]
pub struct LP_TCM_ROM_RDN_ECO_CS_SPEC;
unsafe impl crate::RegisterSpec for LP_TCM_ROM_RDN_ECO_CS_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
