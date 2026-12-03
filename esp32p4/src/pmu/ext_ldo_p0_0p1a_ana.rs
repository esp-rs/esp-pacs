#[doc = "Register `EXT_LDO_P0_0P1A_ANA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `EXT_LDO_P0_0P1A_ANA` writer"]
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
    #[doc = "Bits 23:25 - need_des"]
    #[inline(always)]
    pub fn ana_0p1a_mul_0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 7) as u8)
    }
    #[doc = "Bit 26 - need_des"]
    #[inline(always)]
    pub fn ana_0p1a_en_vdet_0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn ana_0p1a_en_cur_lim_0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bits 28:31 - need_des"]
    #[inline(always)]
    pub fn ana_0p1a_dref_0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 23:25 - need_des"]
    #[inline(always)]
    pub fn ana_0p1a_mul_0(&mut self) -> crate::FieldWriter<'_, EXT_LDO_P0_0P1A_ANA_SPEC, 3> {
        <crate::FieldWriter<'_, EXT_LDO_P0_0P1A_ANA_SPEC, 3>>::new(self, 23)
    }
    #[doc = "Bit 26 - need_des"]
    #[inline(always)]
    pub fn ana_0p1a_en_vdet_0(&mut self) -> crate::BitWriter<'_, EXT_LDO_P0_0P1A_ANA_SPEC> {
        <crate::BitWriter<'_, EXT_LDO_P0_0P1A_ANA_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn ana_0p1a_en_cur_lim_0(&mut self) -> crate::BitWriter<'_, EXT_LDO_P0_0P1A_ANA_SPEC> {
        <crate::BitWriter<'_, EXT_LDO_P0_0P1A_ANA_SPEC>>::new(self, 27)
    }
    #[doc = "Bits 28:31 - need_des"]
    #[inline(always)]
    pub fn ana_0p1a_dref_0(&mut self) -> crate::FieldWriter<'_, EXT_LDO_P0_0P1A_ANA_SPEC, 4> {
        <crate::FieldWriter<'_, EXT_LDO_P0_0P1A_ANA_SPEC, 4>>::new(self, 28)
    }
}
#[doc = "`EXT_LDO_P0_0P1A_ANA` register"]
pub struct EXT_LDO_P0_0P1A_ANA_SPEC;
unsafe impl crate::RegisterSpec for EXT_LDO_P0_0P1A_ANA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xb100_0000;
}
