#[doc = "Register `PIN%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PIN%s` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures whether or not to synchronize GPIO input data on either edge of IO MUX operating clock for the second-level synchronization.\\\\ 0: Not synchronize\\\\ 1: Synchronize on falling edge\\\\ 2: Synchronize on rising edge\\\\ 3: Synchronize on rising edge\\\\\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SYNC_BYPASS {
    #[doc = "0: Disable input synchronization."]
    Disable = 0,
    #[doc = "1: Synchronize on falling edge."]
    NegEdge = 1,
    #[doc = "2: Synchronize on rising edge."]
    PosEdge = 2,
}
impl From<SYNC_BYPASS> for u8 {
    #[inline(always)]
    fn from(variant: SYNC_BYPASS) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for SYNC_BYPASS {
    type Ux = u8;
}
impl crate::IsEnum for SYNC_BYPASS {}
impl crate::FieldReader<SYNC_BYPASS> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<SYNC_BYPASS> {
        match self.bits {
            0 => Some(SYNC_BYPASS::Disable),
            1 => Some(SYNC_BYPASS::NegEdge),
            2 => Some(SYNC_BYPASS::PosEdge),
            _ => None,
        }
    }
    #[doc = "Disable input synchronization."]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == SYNC_BYPASS::Disable
    }
    #[doc = "Synchronize on falling edge."]
    #[inline(always)]
    pub fn is_neg_edge(&self) -> bool {
        *self == SYNC_BYPASS::NegEdge
    }
    #[doc = "Synchronize on rising edge."]
    #[inline(always)]
    pub fn is_pos_edge(&self) -> bool {
        *self == SYNC_BYPASS::PosEdge
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, SYNC_BYPASS>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Disable input synchronization."]
    #[inline(always)]
    pub fn disable(self) -> &'a mut REG::W {
        self.variant(SYNC_BYPASS::Disable)
    }
    #[doc = "Synchronize on falling edge."]
    #[inline(always)]
    pub fn neg_edge(self) -> &'a mut REG::W {
        self.variant(SYNC_BYPASS::NegEdge)
    }
    #[doc = "Synchronize on rising edge."]
    #[inline(always)]
    pub fn pos_edge(self) -> &'a mut REG::W {
        self.variant(SYNC_BYPASS::PosEdge)
    }
}
#[doc = "Configures to select pin drive mode. \\\\ 0: Normal output\\\\ 1: Open drain output \\\\\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PAD_DRIVER {
    #[doc = "0: Normal push-pull output."]
    Normal    = 0,
    #[doc = "1: Open-drain output."]
    OpenDrain = 1,
}
impl From<PAD_DRIVER> for bool {
    #[inline(always)]
    fn from(variant: PAD_DRIVER) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<PAD_DRIVER> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> PAD_DRIVER {
        match self.bits {
            false => PAD_DRIVER::Normal,
            true => PAD_DRIVER::OpenDrain,
        }
    }
    #[doc = "Normal push-pull output."]
    #[inline(always)]
    pub fn is_normal(&self) -> bool {
        *self == PAD_DRIVER::Normal
    }
    #[doc = "Open-drain output."]
    #[inline(always)]
    pub fn is_open_drain(&self) -> bool {
        *self == PAD_DRIVER::OpenDrain
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, PAD_DRIVER>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Normal push-pull output."]
    #[inline(always)]
    pub fn normal(self) -> &'a mut REG::W {
        self.variant(PAD_DRIVER::Normal)
    }
    #[doc = "Open-drain output."]
    #[inline(always)]
    pub fn open_drain(self) -> &'a mut REG::W {
        self.variant(PAD_DRIVER::OpenDrain)
    }
}
#[doc = "Configures GPIO interrupt type.\\\\ 0: GPIO interrupt disabled\\\\ 1: Rising edge trigger\\\\ 2: Falling edge trigger\\\\ 3: Any edge trigger\\\\ 4: Low level trigger\\\\ 5: High level trigger\\\\\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum INT_TYPE {
    #[doc = "0: Disable GPIO interrupt."]
    Disable   = 0,
    #[doc = "1: Trigger on rising edge."]
    PosEdge   = 1,
    #[doc = "2: Trigger on falling edge."]
    NegEdge   = 2,
    #[doc = "3: Trigger on any edge."]
    AnyEdge   = 3,
    #[doc = "4: Trigger on low level."]
    LowLevel  = 4,
    #[doc = "5: Trigger on high level."]
    HighLevel = 5,
}
impl From<INT_TYPE> for u8 {
    #[inline(always)]
    fn from(variant: INT_TYPE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for INT_TYPE {
    type Ux = u8;
}
impl crate::IsEnum for INT_TYPE {}
impl crate::FieldReader<INT_TYPE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<INT_TYPE> {
        match self.bits {
            0 => Some(INT_TYPE::Disable),
            1 => Some(INT_TYPE::PosEdge),
            2 => Some(INT_TYPE::NegEdge),
            3 => Some(INT_TYPE::AnyEdge),
            4 => Some(INT_TYPE::LowLevel),
            5 => Some(INT_TYPE::HighLevel),
            _ => None,
        }
    }
    #[doc = "Disable GPIO interrupt."]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == INT_TYPE::Disable
    }
    #[doc = "Trigger on rising edge."]
    #[inline(always)]
    pub fn is_pos_edge(&self) -> bool {
        *self == INT_TYPE::PosEdge
    }
    #[doc = "Trigger on falling edge."]
    #[inline(always)]
    pub fn is_neg_edge(&self) -> bool {
        *self == INT_TYPE::NegEdge
    }
    #[doc = "Trigger on any edge."]
    #[inline(always)]
    pub fn is_any_edge(&self) -> bool {
        *self == INT_TYPE::AnyEdge
    }
    #[doc = "Trigger on low level."]
    #[inline(always)]
    pub fn is_low_level(&self) -> bool {
        *self == INT_TYPE::LowLevel
    }
    #[doc = "Trigger on high level."]
    #[inline(always)]
    pub fn is_high_level(&self) -> bool {
        *self == INT_TYPE::HighLevel
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, INT_TYPE>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Disable GPIO interrupt."]
    #[inline(always)]
    pub fn disable(self) -> &'a mut REG::W {
        self.variant(INT_TYPE::Disable)
    }
    #[doc = "Trigger on rising edge."]
    #[inline(always)]
    pub fn pos_edge(self) -> &'a mut REG::W {
        self.variant(INT_TYPE::PosEdge)
    }
    #[doc = "Trigger on falling edge."]
    #[inline(always)]
    pub fn neg_edge(self) -> &'a mut REG::W {
        self.variant(INT_TYPE::NegEdge)
    }
    #[doc = "Trigger on any edge."]
    #[inline(always)]
    pub fn any_edge(self) -> &'a mut REG::W {
        self.variant(INT_TYPE::AnyEdge)
    }
    #[doc = "Trigger on low level."]
    #[inline(always)]
    pub fn low_level(self) -> &'a mut REG::W {
        self.variant(INT_TYPE::LowLevel)
    }
    #[doc = "Trigger on high level."]
    #[inline(always)]
    pub fn high_level(self) -> &'a mut REG::W {
        self.variant(INT_TYPE::HighLevel)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - Configures whether or not to synchronize GPIO input data on either edge of IO MUX operating clock for the second-level synchronization.\\\\ 0: Not synchronize\\\\ 1: Synchronize on falling edge\\\\ 2: Synchronize on rising edge\\\\ 3: Synchronize on rising edge\\\\"]
    #[inline(always)]
    pub fn sync2_bypass(&self) -> crate::FieldReader<SYNC_BYPASS> {
        <crate::FieldReader<SYNC_BYPASS>>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - Configures to select pin drive mode. \\\\ 0: Normal output\\\\ 1: Open drain output \\\\"]
    #[inline(always)]
    pub fn pad_driver(&self) -> crate::BitReader<PAD_DRIVER> {
        <crate::BitReader<PAD_DRIVER>>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:4 - Configures whether or not to synchronize GPIO input data on either edge of IO MUX operating clock for the first-level synchronization.\\\\ 0: Not synchronize\\\\ 1: Synchronize on falling edge\\\\ 2: Synchronize on rising edge\\\\ 3: Synchronize on rising edge\\\\"]
    #[inline(always)]
    pub fn sync1_bypass(&self) -> crate::FieldReader<SYNC_BYPASS> {
        <crate::FieldReader<SYNC_BYPASS>>::new(((self.bits >> 3) & 3) as u8)
    }
    #[doc = "Bits 7:9 - Configures GPIO interrupt type.\\\\ 0: GPIO interrupt disabled\\\\ 1: Rising edge trigger\\\\ 2: Falling edge trigger\\\\ 3: Any edge trigger\\\\ 4: Low level trigger\\\\ 5: High level trigger\\\\"]
    #[inline(always)]
    pub fn int_type(&self) -> crate::FieldReader<INT_TYPE> {
        <crate::FieldReader<INT_TYPE>>::new(((self.bits >> 7) & 7) as u8)
    }
    #[doc = "Bit 10 - Configures whether or not to enable GPIO wake-up function.\\\\ 0: Disable\\\\ 1: Enable\\\\ This function only wakes up the CPU from Light-sleep. \\\\"]
    #[inline(always)]
    pub fn wakeup_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bits 13:17 - Configures whether or not to enable gpio_int_0 or gpio_int_1 or gpio_int_2 or gpio_int_3(need update in different project). - bit13: Configures whether or not to enable gpio_int_0(need update in different project):\\\\ 0: Disable\\\\ 1: Enable\\\\ - bit14: Configures whether or not to enable gpio_int_1(need update in different project):\\\\ 0: Disable\\\\ 1: Enable\\\\ - bit15: Configures whether or not to enable gpio_int_2(need update in different project):\\\\ 0: Disable\\\\ 1: Enable\\\\ - bit16: Configures whether or not to enable gpio_int_3(need update in different project):\\\\ 0: Disable\\\\ 1: Enable\\\\ - bit17: invalid"]
    #[inline(always)]
    pub fn int_ena(&self) -> crate::FieldReader {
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
    #[doc = "Bits 0:1 - Configures whether or not to synchronize GPIO input data on either edge of IO MUX operating clock for the second-level synchronization.\\\\ 0: Not synchronize\\\\ 1: Synchronize on falling edge\\\\ 2: Synchronize on rising edge\\\\ 3: Synchronize on rising edge\\\\"]
    #[inline(always)]
    pub fn sync2_bypass(&mut self) -> crate::FieldWriter<'_, PIN_SPEC, 2, SYNC_BYPASS> {
        <crate::FieldWriter<'_, PIN_SPEC, 2, SYNC_BYPASS>>::new(self, 0)
    }
    #[doc = "Bit 2 - Configures to select pin drive mode. \\\\ 0: Normal output\\\\ 1: Open drain output \\\\"]
    #[inline(always)]
    pub fn pad_driver(&mut self) -> crate::BitWriter<'_, PIN_SPEC, PAD_DRIVER> {
        <crate::BitWriter<'_, PIN_SPEC, PAD_DRIVER>>::new(self, 2)
    }
    #[doc = "Bits 3:4 - Configures whether or not to synchronize GPIO input data on either edge of IO MUX operating clock for the first-level synchronization.\\\\ 0: Not synchronize\\\\ 1: Synchronize on falling edge\\\\ 2: Synchronize on rising edge\\\\ 3: Synchronize on rising edge\\\\"]
    #[inline(always)]
    pub fn sync1_bypass(&mut self) -> crate::FieldWriter<'_, PIN_SPEC, 2, SYNC_BYPASS> {
        <crate::FieldWriter<'_, PIN_SPEC, 2, SYNC_BYPASS>>::new(self, 3)
    }
    #[doc = "Bits 7:9 - Configures GPIO interrupt type.\\\\ 0: GPIO interrupt disabled\\\\ 1: Rising edge trigger\\\\ 2: Falling edge trigger\\\\ 3: Any edge trigger\\\\ 4: Low level trigger\\\\ 5: High level trigger\\\\"]
    #[inline(always)]
    pub fn int_type(&mut self) -> crate::FieldWriter<'_, PIN_SPEC, 3, INT_TYPE> {
        <crate::FieldWriter<'_, PIN_SPEC, 3, INT_TYPE>>::new(self, 7)
    }
    #[doc = "Bit 10 - Configures whether or not to enable GPIO wake-up function.\\\\ 0: Disable\\\\ 1: Enable\\\\ This function only wakes up the CPU from Light-sleep. \\\\"]
    #[inline(always)]
    pub fn wakeup_enable(&mut self) -> crate::BitWriter<'_, PIN_SPEC> {
        <crate::BitWriter<'_, PIN_SPEC>>::new(self, 10)
    }
    #[doc = "Bits 13:17 - Configures whether or not to enable gpio_int_0 or gpio_int_1 or gpio_int_2 or gpio_int_3(need update in different project). - bit13: Configures whether or not to enable gpio_int_0(need update in different project):\\\\ 0: Disable\\\\ 1: Enable\\\\ - bit14: Configures whether or not to enable gpio_int_1(need update in different project):\\\\ 0: Disable\\\\ 1: Enable\\\\ - bit15: Configures whether or not to enable gpio_int_2(need update in different project):\\\\ 0: Disable\\\\ 1: Enable\\\\ - bit16: Configures whether or not to enable gpio_int_3(need update in different project):\\\\ 0: Disable\\\\ 1: Enable\\\\ - bit17: invalid"]
    #[inline(always)]
    pub fn int_ena(&mut self) -> crate::FieldWriter<'_, PIN_SPEC, 5> {
        <crate::FieldWriter<'_, PIN_SPEC, 5>>::new(self, 13)
    }
}
#[doc = "`PIN%s` register"]
pub struct PIN_SPEC;
unsafe impl crate::RegisterSpec for PIN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
