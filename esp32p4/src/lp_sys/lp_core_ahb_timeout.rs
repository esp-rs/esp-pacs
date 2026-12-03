#[doc = "Register `LP_CORE_AHB_TIMEOUT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LP_CORE_AHB_TIMEOUT` writer"]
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
    #[doc = "Bit 0 - set this field to 1 to enable lp core ahb timeout handle"]
    #[inline(always)]
    pub fn en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:16 - This field used to set lp core ahb bus timeout threshold"]
    #[inline(always)]
    pub fn thres(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 1) & 0xffff) as u16)
    }
    #[doc = "Bit 17 - set this field to 1 to enable lp2hp ahb timeout handle"]
    #[inline(always)]
    pub fn lp2hp_ahb_timeout_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bits 18:22 - This field used to set lp2hp ahb bus timeout threshold"]
    #[inline(always)]
    pub fn lp2hp_ahb_timeout_thres(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - set this field to 1 to enable lp core ahb timeout handle"]
    #[inline(always)]
    pub fn en(&mut self) -> crate::BitWriter<'_, LP_CORE_AHB_TIMEOUT_SPEC> {
        <crate::BitWriter<'_, LP_CORE_AHB_TIMEOUT_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:16 - This field used to set lp core ahb bus timeout threshold"]
    #[inline(always)]
    pub fn thres(&mut self) -> crate::FieldWriter<'_, LP_CORE_AHB_TIMEOUT_SPEC, 16, u16> {
        <crate::FieldWriter<'_, LP_CORE_AHB_TIMEOUT_SPEC, 16, u16>>::new(self, 1)
    }
    #[doc = "Bit 17 - set this field to 1 to enable lp2hp ahb timeout handle"]
    #[inline(always)]
    pub fn lp2hp_ahb_timeout_en(&mut self) -> crate::BitWriter<'_, LP_CORE_AHB_TIMEOUT_SPEC> {
        <crate::BitWriter<'_, LP_CORE_AHB_TIMEOUT_SPEC>>::new(self, 17)
    }
    #[doc = "Bits 18:22 - This field used to set lp2hp ahb bus timeout threshold"]
    #[inline(always)]
    pub fn lp2hp_ahb_timeout_thres(
        &mut self,
    ) -> crate::FieldWriter<'_, LP_CORE_AHB_TIMEOUT_SPEC, 5> {
        <crate::FieldWriter<'_, LP_CORE_AHB_TIMEOUT_SPEC, 5>>::new(self, 18)
    }
}
#[doc = "`LP_CORE_AHB_TIMEOUT` register"]
pub struct LP_CORE_AHB_TIMEOUT_SPEC;
unsafe impl crate::RegisterSpec for LP_CORE_AHB_TIMEOUT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x007f_ffff;
}
