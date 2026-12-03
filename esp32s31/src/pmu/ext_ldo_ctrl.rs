#[doc = "Register `EXT_LDO_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `EXT_LDO_CTRL` writer"]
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
    pub fn ext_ldo_tie_high(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn ext_ldo_en_vdet(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - need_des"]
    #[inline(always)]
    pub fn ext_cur_lim(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:5 - need_des"]
    #[inline(always)]
    pub fn ext_ldo_mul(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 7) as u8)
    }
    #[doc = "Bits 6:9 - need_des"]
    #[inline(always)]
    pub fn ext_ldo_dref(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 0x0f) as u8)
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
    pub fn ext_ldo_tie_high(&mut self) -> crate::BitWriter<'_, EXT_LDO_CTRL_SPEC> {
        <crate::BitWriter<'_, EXT_LDO_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn ext_ldo_en_vdet(&mut self) -> crate::BitWriter<'_, EXT_LDO_CTRL_SPEC> {
        <crate::BitWriter<'_, EXT_LDO_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - need_des"]
    #[inline(always)]
    pub fn ext_cur_lim(&mut self) -> crate::BitWriter<'_, EXT_LDO_CTRL_SPEC> {
        <crate::BitWriter<'_, EXT_LDO_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bits 3:5 - need_des"]
    #[inline(always)]
    pub fn ext_ldo_mul(&mut self) -> crate::FieldWriter<'_, EXT_LDO_CTRL_SPEC, 3> {
        <crate::FieldWriter<'_, EXT_LDO_CTRL_SPEC, 3>>::new(self, 3)
    }
    #[doc = "Bits 6:9 - need_des"]
    #[inline(always)]
    pub fn ext_ldo_dref(&mut self) -> crate::FieldWriter<'_, EXT_LDO_CTRL_SPEC, 4> {
        <crate::FieldWriter<'_, EXT_LDO_CTRL_SPEC, 4>>::new(self, 6)
    }
}
#[doc = "`EXT_LDO_CTRL` register"]
pub struct EXT_LDO_CTRL_SPEC;
unsafe impl crate::RegisterSpec for EXT_LDO_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
