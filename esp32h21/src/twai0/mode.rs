#[doc = "Register `MODE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MODE` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "1:single, the single acceptance filter option is enabled (one filter with the length of 32 bit is active). 0:dual, the dual acceptance filter option is enabled (two filters, each with the length of 16 bit are active).\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RX_FILTER_MODE {
    #[doc = "0: Dual acceptance filter mode (two 16-bit filters)."]
    Dual   = 0,
    #[doc = "1: Single acceptance filter mode (one 32-bit filter)."]
    Single = 1,
}
impl From<RX_FILTER_MODE> for bool {
    #[inline(always)]
    fn from(variant: RX_FILTER_MODE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<RX_FILTER_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> RX_FILTER_MODE {
        match self.bits {
            false => RX_FILTER_MODE::Dual,
            true => RX_FILTER_MODE::Single,
        }
    }
    #[doc = "Dual acceptance filter mode (two 16-bit filters)."]
    #[inline(always)]
    pub fn is_dual(&self) -> bool {
        *self == RX_FILTER_MODE::Dual
    }
    #[doc = "Single acceptance filter mode (one 32-bit filter)."]
    #[inline(always)]
    pub fn is_single(&self) -> bool {
        *self == RX_FILTER_MODE::Single
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, RX_FILTER_MODE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Dual acceptance filter mode (two 16-bit filters)."]
    #[inline(always)]
    pub fn dual(self) -> &'a mut REG::W {
        self.variant(RX_FILTER_MODE::Dual)
    }
    #[doc = "Single acceptance filter mode (one 32-bit filter)."]
    #[inline(always)]
    pub fn single(self) -> &'a mut REG::W {
        self.variant(RX_FILTER_MODE::Single)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - 1: reset, detection of a set reset mode bit results in aborting the current transmission/reception of a message and entering the reset mode. 0: normal, on the '1-to-0' transition of the reset mode bit, the TWAI controller returns to the operating mode."]
    #[inline(always)]
    pub fn reset_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - 1: listen only, in this mode the TWAI controller would give no acknowledge to the TWAI-bus, even if a message is received successfully. The error counters are stopped at the current value. 0: normal."]
    #[inline(always)]
    pub fn listen_only_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - 1: self test, in this mode a full node test is possible without any other active node on the bus using the self reception request command. The TWAI controller will perform a successful transmission, even if there is no acknowledge received. 0: normal, an acknowledge is required for successful transmission."]
    #[inline(always)]
    pub fn self_test_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - 1:single, the single acceptance filter option is enabled (one filter with the length of 32 bit is active). 0:dual, the dual acceptance filter option is enabled (two filters, each with the length of 16 bit are active)."]
    #[inline(always)]
    pub fn rx_filter_mode(&self) -> crate::BitReader<RX_FILTER_MODE> {
        <crate::BitReader<RX_FILTER_MODE>>::new(((self.bits >> 3) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - 1: reset, detection of a set reset mode bit results in aborting the current transmission/reception of a message and entering the reset mode. 0: normal, on the '1-to-0' transition of the reset mode bit, the TWAI controller returns to the operating mode."]
    #[inline(always)]
    pub fn reset_mode(&mut self) -> crate::BitWriter<'_, MODE_SPEC> {
        <crate::BitWriter<'_, MODE_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - 1: listen only, in this mode the TWAI controller would give no acknowledge to the TWAI-bus, even if a message is received successfully. The error counters are stopped at the current value. 0: normal."]
    #[inline(always)]
    pub fn listen_only_mode(&mut self) -> crate::BitWriter<'_, MODE_SPEC> {
        <crate::BitWriter<'_, MODE_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - 1: self test, in this mode a full node test is possible without any other active node on the bus using the self reception request command. The TWAI controller will perform a successful transmission, even if there is no acknowledge received. 0: normal, an acknowledge is required for successful transmission."]
    #[inline(always)]
    pub fn self_test_mode(&mut self) -> crate::BitWriter<'_, MODE_SPEC> {
        <crate::BitWriter<'_, MODE_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - 1:single, the single acceptance filter option is enabled (one filter with the length of 32 bit is active). 0:dual, the dual acceptance filter option is enabled (two filters, each with the length of 16 bit are active)."]
    #[inline(always)]
    pub fn rx_filter_mode(&mut self) -> crate::BitWriter<'_, MODE_SPEC, RX_FILTER_MODE> {
        <crate::BitWriter<'_, MODE_SPEC, RX_FILTER_MODE>>::new(self, 3)
    }
}
#[doc = "`MODE` register"]
pub struct MODE_SPEC;
unsafe impl crate::RegisterSpec for MODE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x01;
}
