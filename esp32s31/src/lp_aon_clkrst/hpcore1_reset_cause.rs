#[doc = "Register `HPCORE1_RESET_CAUSE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HPCORE1_RESET_CAUSE` writer"]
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
    pub fn hpcore1_reset_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:6 - 6'h1: POR reset 6'h3: digital system software reset 6'h5: PMU HP system power down reset 6'h7: HP system reset from HP watchdog0 6'h8: HP system reset from HP watchdog1 6'h9: HP system reset from LP watchdog 6'hb: HP core reset from HP watchdog 6'hc: HP core software reset 6'hd: HP core reset from LP watchdog 6'hf: brown out reset 6'h10: LP watchdog chip reset 6'h12: super watch dog reset 6'h13: glitch reset 6'h14: efuse crc error reset 6'h16: HP usb jtag chip reset 6'h17: HP usb uart chip reset 6'h18: HP jtag reset 6'h1a: HP core lockup"]
    #[inline(always)]
    pub fn hpcore1_reset_cause(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn clr(&mut self) -> crate::BitWriter<'_, HPCORE1_RESET_CAUSE_SPEC> {
        <crate::BitWriter<'_, HPCORE1_RESET_CAUSE_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn hpcore1_reset_flag_clr(&mut self) -> crate::BitWriter<'_, HPCORE1_RESET_CAUSE_SPEC> {
        <crate::BitWriter<'_, HPCORE1_RESET_CAUSE_SPEC>>::new(self, 31)
    }
}
#[doc = "`HPCORE1_RESET_CAUSE` register"]
pub struct HPCORE1_RESET_CAUSE_SPEC;
unsafe impl crate::RegisterSpec for HPCORE1_RESET_CAUSE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
