#[doc = "Register `BUS_TIMING_0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BUS_TIMING_0` writer"]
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
    #[doc = "Bits 0:13 - The period of the TWAI system clock is programmable and determines the individual bit timing. Software has R/W permission in reset mode and RO permission in operation mode."]
    #[inline(always)]
    pub fn baud_presc(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x3fff) as u16)
    }
    #[doc = "Bits 14:15 - The synchronization jump width defines the maximum number of clock cycles a bit period may be shortened or lengthened. Software has R/W permission in reset mode and RO in operation mode."]
    #[inline(always)]
    pub fn sync_jump_width(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:13 - The period of the TWAI system clock is programmable and determines the individual bit timing. Software has R/W permission in reset mode and RO permission in operation mode."]
    #[inline(always)]
    pub fn baud_presc(&mut self) -> crate::FieldWriter<'_, BUS_TIMING_0_SPEC, 14, u16> {
        <crate::FieldWriter<'_, BUS_TIMING_0_SPEC, 14, u16>>::new(self, 0)
    }
    #[doc = "Bits 14:15 - The synchronization jump width defines the maximum number of clock cycles a bit period may be shortened or lengthened. Software has R/W permission in reset mode and RO in operation mode."]
    #[inline(always)]
    pub fn sync_jump_width(&mut self) -> crate::FieldWriter<'_, BUS_TIMING_0_SPEC, 2> {
        <crate::FieldWriter<'_, BUS_TIMING_0_SPEC, 2>>::new(self, 14)
    }
}
#[doc = "`BUS_TIMING_0` register"]
pub struct BUS_TIMING_0_SPEC;
unsafe impl crate::RegisterSpec for BUS_TIMING_0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
