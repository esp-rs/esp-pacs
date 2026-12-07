#[doc = "Register `BROWN_OUT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BROWN_OUT` writer"]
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
    #[doc = "Bit 0 - Enables the brown_out2 to initiate a chip reset."]
    #[inline(always)]
    pub fn brown_out2_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 4:13 - Configures the waiting cycle before sending an interrupt."]
    #[inline(always)]
    pub fn int_wait(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 4) & 0x03ff) as u16)
    }
    #[doc = "Bit 14 - Set this bit to enable PD the flash when a brown-out happens."]
    #[inline(always)]
    pub fn close_flash_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Set this bit to enable PD the RF circuits when a brown-out happens."]
    #[inline(always)]
    pub fn pd_rf_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:25 - Configures the waiting cycle before the reset after a brown-out."]
    #[inline(always)]
    pub fn rst_wait(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0x03ff) as u16)
    }
    #[doc = "Bit 26 - Enables to reset brown-out."]
    #[inline(always)]
    pub fn rst_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Selects the reset type when a brown-out happens. 1: chip reset 0: system reset."]
    #[inline(always)]
    pub fn rst_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 30 - Set this bit to enable brown-out detection."]
    #[inline(always)]
    pub fn ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Indicates the status of the brown-out signal."]
    #[inline(always)]
    pub fn det(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - Enables the brown_out2 to initiate a chip reset."]
    #[inline(always)]
    pub fn brown_out2_ena(&mut self) -> crate::BitWriter<'_, BROWN_OUT_SPEC> {
        <crate::BitWriter<'_, BROWN_OUT_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 4:13 - Configures the waiting cycle before sending an interrupt."]
    #[inline(always)]
    pub fn int_wait(&mut self) -> crate::FieldWriter<'_, BROWN_OUT_SPEC, 10, u16> {
        <crate::FieldWriter<'_, BROWN_OUT_SPEC, 10, u16>>::new(self, 4)
    }
    #[doc = "Bit 14 - Set this bit to enable PD the flash when a brown-out happens."]
    #[inline(always)]
    pub fn close_flash_ena(&mut self) -> crate::BitWriter<'_, BROWN_OUT_SPEC> {
        <crate::BitWriter<'_, BROWN_OUT_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Set this bit to enable PD the RF circuits when a brown-out happens."]
    #[inline(always)]
    pub fn pd_rf_ena(&mut self) -> crate::BitWriter<'_, BROWN_OUT_SPEC> {
        <crate::BitWriter<'_, BROWN_OUT_SPEC>>::new(self, 15)
    }
    #[doc = "Bits 16:25 - Configures the waiting cycle before the reset after a brown-out."]
    #[inline(always)]
    pub fn rst_wait(&mut self) -> crate::FieldWriter<'_, BROWN_OUT_SPEC, 10, u16> {
        <crate::FieldWriter<'_, BROWN_OUT_SPEC, 10, u16>>::new(self, 16)
    }
    #[doc = "Bit 26 - Enables to reset brown-out."]
    #[inline(always)]
    pub fn rst_ena(&mut self) -> crate::BitWriter<'_, BROWN_OUT_SPEC> {
        <crate::BitWriter<'_, BROWN_OUT_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - Selects the reset type when a brown-out happens. 1: chip reset 0: system reset."]
    #[inline(always)]
    pub fn rst_sel(&mut self) -> crate::BitWriter<'_, BROWN_OUT_SPEC> {
        <crate::BitWriter<'_, BROWN_OUT_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 29 - Clears the brown-out counter."]
    #[inline(always)]
    pub fn cnt_clr(&mut self) -> crate::BitWriter<'_, BROWN_OUT_SPEC> {
        <crate::BitWriter<'_, BROWN_OUT_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Set this bit to enable brown-out detection."]
    #[inline(always)]
    pub fn ena(&mut self) -> crate::BitWriter<'_, BROWN_OUT_SPEC> {
        <crate::BitWriter<'_, BROWN_OUT_SPEC>>::new(self, 30)
    }
}
#[doc = "`BROWN_OUT` register"]
pub struct BROWN_OUT_SPEC;
unsafe impl crate::RegisterSpec for BROWN_OUT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x03ff_2ff1;
}
