#[doc = "Register `CPUSDIO_INT1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CPUSDIO_INT1` writer"]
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
    #[doc = "Bits 0:7 - SDIO's extent GPIO32~39 interrupt"]
    #[inline(always)]
    pub fn sdio_int_h(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn pin_pad_driver(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 7:9"]
    #[inline(always)]
    pub fn pin_int_type(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 7) as u8)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn pin_wakeup_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bits 11:12"]
    #[inline(always)]
    pub fn pin_config(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 3) as u8)
    }
    #[doc = "Bits 13:17"]
    #[inline(always)]
    pub fn pin_int_ena(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 13) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn pin_pad_driver(&mut self) -> crate::BitWriter<'_, CPUSDIO_INT1_SPEC> {
        <crate::BitWriter<'_, CPUSDIO_INT1_SPEC>>::new(self, 2)
    }
    #[doc = "Bits 7:9"]
    #[inline(always)]
    pub fn pin_int_type(&mut self) -> crate::FieldWriter<'_, CPUSDIO_INT1_SPEC, 3> {
        <crate::FieldWriter<'_, CPUSDIO_INT1_SPEC, 3>>::new(self, 7)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn pin_wakeup_enable(&mut self) -> crate::BitWriter<'_, CPUSDIO_INT1_SPEC> {
        <crate::BitWriter<'_, CPUSDIO_INT1_SPEC>>::new(self, 10)
    }
    #[doc = "Bits 11:12"]
    #[inline(always)]
    pub fn pin_config(&mut self) -> crate::FieldWriter<'_, CPUSDIO_INT1_SPEC, 2> {
        <crate::FieldWriter<'_, CPUSDIO_INT1_SPEC, 2>>::new(self, 11)
    }
    #[doc = "Bits 13:17"]
    #[inline(always)]
    pub fn pin_int_ena(&mut self) -> crate::FieldWriter<'_, CPUSDIO_INT1_SPEC, 5> {
        <crate::FieldWriter<'_, CPUSDIO_INT1_SPEC, 5>>::new(self, 13)
    }
}
#[doc = "`CPUSDIO_INT1` register"]
pub struct CPUSDIO_INT1_SPEC;
unsafe impl crate::RegisterSpec for CPUSDIO_INT1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
