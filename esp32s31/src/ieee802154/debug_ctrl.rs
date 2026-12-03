#[doc = "Register `DEBUG_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DEBUG_CTRL` writer"]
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
    #[doc = "Bits 0:2"]
    #[inline(always)]
    pub fn debug_signal_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 8:11"]
    #[inline(always)]
    pub fn debug_trigger_state_select(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:15"]
    #[inline(always)]
    pub fn debug_ser_debug_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bits 16:20"]
    #[inline(always)]
    pub fn debug_trigger_state_match_value(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0x1f) as u8)
    }
    #[doc = "Bits 24:26"]
    #[inline(always)]
    pub fn debug_trigger_pulse_select(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 7) as u8)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn debug_state_match_dump_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn debug_trigger_dump_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:2"]
    #[inline(always)]
    pub fn debug_signal_sel(&mut self) -> crate::FieldWriter<'_, DEBUG_CTRL_SPEC, 3> {
        <crate::FieldWriter<'_, DEBUG_CTRL_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bits 8:11"]
    #[inline(always)]
    pub fn debug_trigger_state_select(&mut self) -> crate::FieldWriter<'_, DEBUG_CTRL_SPEC, 4> {
        <crate::FieldWriter<'_, DEBUG_CTRL_SPEC, 4>>::new(self, 8)
    }
    #[doc = "Bits 12:15"]
    #[inline(always)]
    pub fn debug_ser_debug_sel(&mut self) -> crate::FieldWriter<'_, DEBUG_CTRL_SPEC, 4> {
        <crate::FieldWriter<'_, DEBUG_CTRL_SPEC, 4>>::new(self, 12)
    }
    #[doc = "Bits 16:20"]
    #[inline(always)]
    pub fn debug_trigger_state_match_value(
        &mut self,
    ) -> crate::FieldWriter<'_, DEBUG_CTRL_SPEC, 5> {
        <crate::FieldWriter<'_, DEBUG_CTRL_SPEC, 5>>::new(self, 16)
    }
    #[doc = "Bits 24:26"]
    #[inline(always)]
    pub fn debug_trigger_pulse_select(&mut self) -> crate::FieldWriter<'_, DEBUG_CTRL_SPEC, 3> {
        <crate::FieldWriter<'_, DEBUG_CTRL_SPEC, 3>>::new(self, 24)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn debug_state_match_dump_en(&mut self) -> crate::BitWriter<'_, DEBUG_CTRL_SPEC> {
        <crate::BitWriter<'_, DEBUG_CTRL_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn debug_trigger_dump_en(&mut self) -> crate::BitWriter<'_, DEBUG_CTRL_SPEC> {
        <crate::BitWriter<'_, DEBUG_CTRL_SPEC>>::new(self, 31)
    }
}
#[doc = "`DEBUG_CTRL` register"]
pub struct DEBUG_CTRL_SPEC;
unsafe impl crate::RegisterSpec for DEBUG_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
