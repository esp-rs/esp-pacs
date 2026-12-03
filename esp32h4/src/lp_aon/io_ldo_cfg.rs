#[doc = "Register `IO_LDO_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `IO_LDO_CFG` writer"]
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
    #[doc = "Bit 21 - need_des"]
    #[inline(always)]
    pub fn io_ldo_3p3_sw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - need_des"]
    #[inline(always)]
    pub fn io_ldo_3p3_sw_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bits 23:30 - need_des"]
    #[inline(always)]
    pub fn io_ldo_adjust_sw(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 0xff) as u8)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn io_ldo_adjust_sw_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 21 - need_des"]
    #[inline(always)]
    pub fn io_ldo_3p3_sw(&mut self) -> crate::BitWriter<'_, IO_LDO_CFG_SPEC> {
        <crate::BitWriter<'_, IO_LDO_CFG_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - need_des"]
    #[inline(always)]
    pub fn io_ldo_3p3_sw_en(&mut self) -> crate::BitWriter<'_, IO_LDO_CFG_SPEC> {
        <crate::BitWriter<'_, IO_LDO_CFG_SPEC>>::new(self, 22)
    }
    #[doc = "Bits 23:30 - need_des"]
    #[inline(always)]
    pub fn io_ldo_adjust_sw(&mut self) -> crate::FieldWriter<'_, IO_LDO_CFG_SPEC, 8> {
        <crate::FieldWriter<'_, IO_LDO_CFG_SPEC, 8>>::new(self, 23)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn io_ldo_adjust_sw_en(&mut self) -> crate::BitWriter<'_, IO_LDO_CFG_SPEC> {
        <crate::BitWriter<'_, IO_LDO_CFG_SPEC>>::new(self, 31)
    }
}
#[doc = "`IO_LDO_CFG` register"]
pub struct IO_LDO_CFG_SPEC;
unsafe impl crate::RegisterSpec for IO_LDO_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
