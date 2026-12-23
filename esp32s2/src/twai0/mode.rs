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
#[doc = "This bit is used to configure the filter mode. 0: Dual filter mode; 1: Single filter mode.\n\nValue on reset: 0"]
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
    #[doc = "Bit 0 - This bit is used to configure the operating mode of the TWAI Controller. 1: Reset mode; 0: Operating mode."]
    #[inline(always)]
    pub fn reset_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - 1: Listen only mode. In this mode the nodes will only receive messages from the bus, without generating the acknowledge signal nor updating the RX error counter."]
    #[inline(always)]
    pub fn listen_only_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - 1: Self test mode. In this mode the TX nodes can perform a successful transmission without receiving the acknowledge signal. This mode is often used to test a single node with the self reception request command."]
    #[inline(always)]
    pub fn self_test_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - This bit is used to configure the filter mode. 0: Dual filter mode; 1: Single filter mode."]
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
    #[doc = "Bit 0 - This bit is used to configure the operating mode of the TWAI Controller. 1: Reset mode; 0: Operating mode."]
    #[inline(always)]
    pub fn reset_mode(&mut self) -> crate::BitWriter<'_, MODE_SPEC> {
        <crate::BitWriter<'_, MODE_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - 1: Listen only mode. In this mode the nodes will only receive messages from the bus, without generating the acknowledge signal nor updating the RX error counter."]
    #[inline(always)]
    pub fn listen_only_mode(&mut self) -> crate::BitWriter<'_, MODE_SPEC> {
        <crate::BitWriter<'_, MODE_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - 1: Self test mode. In this mode the TX nodes can perform a successful transmission without receiving the acknowledge signal. This mode is often used to test a single node with the self reception request command."]
    #[inline(always)]
    pub fn self_test_mode(&mut self) -> crate::BitWriter<'_, MODE_SPEC> {
        <crate::BitWriter<'_, MODE_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - This bit is used to configure the filter mode. 0: Dual filter mode; 1: Single filter mode."]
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
