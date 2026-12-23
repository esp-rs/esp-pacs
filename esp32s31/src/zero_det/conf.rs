#[doc = "Register `CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "cfg channel scan mode ,0 means one trigger scan all mask channel, 1 means one trigger scan one mask channel\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum COMP_POLL_MODE {
    #[doc = "0: Full scan mode: one trigger scans all enabled channels sequentially."]
    FullScan   = 0,
    #[doc = "1: Single-step polling mode: one trigger scans only the next enabled channel."]
    SingleStep = 1,
}
impl From<COMP_POLL_MODE> for bool {
    #[inline(always)]
    fn from(variant: COMP_POLL_MODE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<COMP_POLL_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> COMP_POLL_MODE {
        match self.bits {
            false => COMP_POLL_MODE::FullScan,
            true => COMP_POLL_MODE::SingleStep,
        }
    }
    #[doc = "Full scan mode: one trigger scans all enabled channels sequentially."]
    #[inline(always)]
    pub fn is_full_scan(&self) -> bool {
        *self == COMP_POLL_MODE::FullScan
    }
    #[doc = "Single-step polling mode: one trigger scans only the next enabled channel."]
    #[inline(always)]
    pub fn is_single_step(&self) -> bool {
        *self == COMP_POLL_MODE::SingleStep
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, COMP_POLL_MODE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Full scan mode: one trigger scans all enabled channels sequentially."]
    #[inline(always)]
    pub fn full_scan(self) -> &'a mut REG::W {
        self.variant(COMP_POLL_MODE::FullScan)
    }
    #[doc = "Single-step polling mode: one trigger scans only the next enabled channel."]
    #[inline(always)]
    pub fn single_step(self) -> &'a mut REG::W {
        self.variant(COMP_POLL_MODE::SingleStep)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:3 - vref pad sel,one hot code and cannot set the same bit with other channels"]
    #[inline(always)]
    pub fn vref_channel_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - Channel 3 comp pad sel,one hot code and cannot set the same bit with other channels"]
    #[inline(always)]
    pub fn comp_channel_3_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:11 - Channel 2 comp pad sel,one hot code and cannot set the same bit with other channels"]
    #[inline(always)]
    pub fn comp_channel_2_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:15 - Channel 1 comp pad sel,one hot code and cannot set the same bit with other channels"]
    #[inline(always)]
    pub fn comp_channel_1_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bit 16 - enable channel 3 event timer to trigger channel 1 event after pad_comp_channel_3_int"]
    #[inline(always)]
    pub fn channel_3_event_timer_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - enable channel 2 event timer to trigger channel 1 event after pad_comp_channel_2_int"]
    #[inline(always)]
    pub fn channel_2_event_timer_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - enable channel 1 event timer to trigger channel 1 event after pad_comp_channel_1_int"]
    #[inline(always)]
    pub fn channel_1_event_timer_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - enable timer to record the time between two continuous zero det int in each channel"]
    #[inline(always)]
    pub fn channel_timer_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bits 20:27 - cfg continuous zero det num to change zero det result"]
    #[inline(always)]
    pub fn limit_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 0xff) as u8)
    }
    #[doc = "Bits 28:30 - mask channel to do pad compare and zero det"]
    #[inline(always)]
    pub fn comp_poll_mask(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 7) as u8)
    }
    #[doc = "Bit 31 - cfg channel scan mode ,0 means one trigger scan all mask channel, 1 means one trigger scan one mask channel"]
    #[inline(always)]
    pub fn comp_poll_mode(&self) -> crate::BitReader<COMP_POLL_MODE> {
        <crate::BitReader<COMP_POLL_MODE>>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - vref pad sel,one hot code and cannot set the same bit with other channels"]
    #[inline(always)]
    pub fn vref_channel_sel(&mut self) -> crate::FieldWriter<'_, CONF_SPEC, 4> {
        <crate::FieldWriter<'_, CONF_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:7 - Channel 3 comp pad sel,one hot code and cannot set the same bit with other channels"]
    #[inline(always)]
    pub fn comp_channel_3_sel(&mut self) -> crate::FieldWriter<'_, CONF_SPEC, 4> {
        <crate::FieldWriter<'_, CONF_SPEC, 4>>::new(self, 4)
    }
    #[doc = "Bits 8:11 - Channel 2 comp pad sel,one hot code and cannot set the same bit with other channels"]
    #[inline(always)]
    pub fn comp_channel_2_sel(&mut self) -> crate::FieldWriter<'_, CONF_SPEC, 4> {
        <crate::FieldWriter<'_, CONF_SPEC, 4>>::new(self, 8)
    }
    #[doc = "Bits 12:15 - Channel 1 comp pad sel,one hot code and cannot set the same bit with other channels"]
    #[inline(always)]
    pub fn comp_channel_1_sel(&mut self) -> crate::FieldWriter<'_, CONF_SPEC, 4> {
        <crate::FieldWriter<'_, CONF_SPEC, 4>>::new(self, 12)
    }
    #[doc = "Bit 16 - enable channel 3 event timer to trigger channel 1 event after pad_comp_channel_3_int"]
    #[inline(always)]
    pub fn channel_3_event_timer_en(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - enable channel 2 event timer to trigger channel 1 event after pad_comp_channel_2_int"]
    #[inline(always)]
    pub fn channel_2_event_timer_en(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - enable channel 1 event timer to trigger channel 1 event after pad_comp_channel_1_int"]
    #[inline(always)]
    pub fn channel_1_event_timer_en(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - enable timer to record the time between two continuous zero det int in each channel"]
    #[inline(always)]
    pub fn channel_timer_en(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 19)
    }
    #[doc = "Bits 20:27 - cfg continuous zero det num to change zero det result"]
    #[inline(always)]
    pub fn limit_cnt(&mut self) -> crate::FieldWriter<'_, CONF_SPEC, 8> {
        <crate::FieldWriter<'_, CONF_SPEC, 8>>::new(self, 20)
    }
    #[doc = "Bits 28:30 - mask channel to do pad compare and zero det"]
    #[inline(always)]
    pub fn comp_poll_mask(&mut self) -> crate::FieldWriter<'_, CONF_SPEC, 3> {
        <crate::FieldWriter<'_, CONF_SPEC, 3>>::new(self, 28)
    }
    #[doc = "Bit 31 - cfg channel scan mode ,0 means one trigger scan all mask channel, 1 means one trigger scan one mask channel"]
    #[inline(always)]
    pub fn comp_poll_mode(&mut self) -> crate::BitWriter<'_, CONF_SPEC, COMP_POLL_MODE> {
        <crate::BitWriter<'_, CONF_SPEC, COMP_POLL_MODE>>::new(self, 31)
    }
}
#[doc = "`CONF` register"]
pub struct CONF_SPEC;
unsafe impl crate::RegisterSpec for CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0050_1248;
}
