#[doc = "Register `HPWDT_CORE0_RST_CTRL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HPWDT_CORE0_RST_CTRL0` writer"]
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
    #[doc = "Bit 0 - Reserved"]
    #[inline(always)]
    pub fn hpcore0_stall_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:8 - Reserved"]
    #[inline(always)]
    pub fn hpcore0_stall_wait_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 0xff) as u8)
    }
    #[doc = "Bits 9:16 - Reserved"]
    #[inline(always)]
    pub fn wdt_hpcore0_rst_len(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Reserved"]
    #[inline(always)]
    pub fn hpcore0_stall_en(&mut self) -> crate::BitWriter<'_, HPWDT_CORE0_RST_CTRL0_SPEC> {
        <crate::BitWriter<'_, HPWDT_CORE0_RST_CTRL0_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:8 - Reserved"]
    #[inline(always)]
    pub fn hpcore0_stall_wait_num(
        &mut self,
    ) -> crate::FieldWriter<'_, HPWDT_CORE0_RST_CTRL0_SPEC, 8> {
        <crate::FieldWriter<'_, HPWDT_CORE0_RST_CTRL0_SPEC, 8>>::new(self, 1)
    }
    #[doc = "Bits 9:16 - Reserved"]
    #[inline(always)]
    pub fn wdt_hpcore0_rst_len(&mut self) -> crate::FieldWriter<'_, HPWDT_CORE0_RST_CTRL0_SPEC, 8> {
        <crate::FieldWriter<'_, HPWDT_CORE0_RST_CTRL0_SPEC, 8>>::new(self, 9)
    }
}
#[doc = "`HPWDT_CORE0_RST_CTRL0` register"]
pub struct HPWDT_CORE0_RST_CTRL0_SPEC;
unsafe impl crate::RegisterSpec for HPWDT_CORE0_RST_CTRL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1011;
}
