#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ptr: *mut u8,
}
unsafe impl Send for RegisterBlock {}
impl RegisterBlock {
    #[doc = "Creates a register block accessor for the given address.\n\n# Safety\n\n`ptr` must point to a register block of this type."]
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr.cast() }
    }
    #[doc = r" Returns the address of the register block."]
    #[inline(always)]
    pub const fn as_ptr(self) -> *mut () {
        self.ptr.cast()
    }
    #[doc = "0x00 - hp_usbotg_phy read/write control register"]
    #[inline(always)]
    pub const fn hp_usbotg_phy_ctrl(self) -> HP_USBOTG_PHY_CTRL {
        unsafe { <HP_USBOTG_PHY_CTRL>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - hp_mcpwm0 read/write control register"]
    #[inline(always)]
    pub const fn hp_mcpwm0_ctrl(self) -> HP_MCPWM0_CTRL {
        unsafe { <HP_MCPWM0_CTRL>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - hp_mcpwm1 read/write control register"]
    #[inline(always)]
    pub const fn hp_mcpwm1_ctrl(self) -> HP_MCPWM1_CTRL {
        unsafe { <HP_MCPWM1_CTRL>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - hp_mcpwm2 read/write control register"]
    #[inline(always)]
    pub const fn hp_mcpwm2_ctrl(self) -> HP_MCPWM2_CTRL {
        unsafe { <HP_MCPWM2_CTRL>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - hp_mcpwm3 read/write control register"]
    #[inline(always)]
    pub const fn hp_mcpwm3_ctrl(self) -> HP_MCPWM3_CTRL {
        unsafe { <HP_MCPWM3_CTRL>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - hp_i2c0 read/write control register"]
    #[inline(always)]
    pub const fn hp_i2c0_ctrl(self) -> HP_I2C0_CTRL {
        unsafe { <HP_I2C0_CTRL>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - hp_i2c1 read/write control register"]
    #[inline(always)]
    pub const fn hp_i2c1_ctrl(self) -> HP_I2C1_CTRL {
        unsafe { <HP_I2C1_CTRL>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - hp_i2s0 read/write control register"]
    #[inline(always)]
    pub const fn hp_i2s0_ctrl(self) -> HP_I2S0_CTRL {
        unsafe { <HP_I2S0_CTRL>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - hp_i2s1 read/write control register"]
    #[inline(always)]
    pub const fn hp_i2s1_ctrl(self) -> HP_I2S1_CTRL {
        unsafe { <HP_I2S1_CTRL>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - hp_pcnt0 read/write control register"]
    #[inline(always)]
    pub const fn hp_pcnt0_ctrl(self) -> HP_PCNT0_CTRL {
        unsafe { <HP_PCNT0_CTRL>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - hp_uart0 read/write control register"]
    #[inline(always)]
    pub const fn hp_uart0_ctrl(self) -> HP_UART0_CTRL {
        unsafe { <HP_UART0_CTRL>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - hp_uart1 read/write control register"]
    #[inline(always)]
    pub const fn hp_uart1_ctrl(self) -> HP_UART1_CTRL {
        unsafe { <HP_UART1_CTRL>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - hp_uart2 read/write control register"]
    #[inline(always)]
    pub const fn hp_uart2_ctrl(self) -> HP_UART2_CTRL {
        unsafe { <HP_UART2_CTRL>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - hp_uart3 read/write control register"]
    #[inline(always)]
    pub const fn hp_uart3_ctrl(self) -> HP_UART3_CTRL {
        unsafe { <HP_UART3_CTRL>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - hp_parlio read/write control register"]
    #[inline(always)]
    pub const fn hp_parlio_ctrl(self) -> HP_PARLIO_CTRL {
        unsafe { <HP_PARLIO_CTRL>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - hp_gpspi2 read/write control register"]
    #[inline(always)]
    pub const fn hp_gpspi2_ctrl(self) -> HP_GPSPI2_CTRL {
        unsafe { <HP_GPSPI2_CTRL>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - hp_gpspi3 read/write control register"]
    #[inline(always)]
    pub const fn hp_gpspi3_ctrl(self) -> HP_GPSPI3_CTRL {
        unsafe { <HP_GPSPI3_CTRL>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - hp_usbdevice read/write control register"]
    #[inline(always)]
    pub const fn hp_usbdevice_ctrl(self) -> HP_USBDEVICE_CTRL {
        unsafe { <HP_USBDEVICE_CTRL>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - hp_ledc0 read/write control register"]
    #[inline(always)]
    pub const fn hp_ledc0_ctrl(self) -> HP_LEDC0_CTRL {
        unsafe { <HP_LEDC0_CTRL>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - hp_etm read/write control register"]
    #[inline(always)]
    pub const fn hp_etm_ctrl(self) -> HP_ETM_CTRL {
        unsafe { <HP_ETM_CTRL>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - hp_twai0 read/write control register"]
    #[inline(always)]
    pub const fn hp_twai0_ctrl(self) -> HP_TWAI0_CTRL {
        unsafe { <HP_TWAI0_CTRL>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - hp_twai1 read/write control register"]
    #[inline(always)]
    pub const fn hp_twai1_ctrl(self) -> HP_TWAI1_CTRL {
        unsafe { <HP_TWAI1_CTRL>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - hp_lcdcam read/write control register"]
    #[inline(always)]
    pub const fn hp_lcdcam_ctrl(self) -> HP_LCDCAM_CTRL {
        unsafe { <HP_LCDCAM_CTRL>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - hp_uhci read/write control register"]
    #[inline(always)]
    pub const fn hp_uhci_ctrl(self) -> HP_UHCI_CTRL {
        unsafe { <HP_UHCI_CTRL>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - hp_systimer read/write control register"]
    #[inline(always)]
    pub const fn hp_systimer_ctrl(self) -> HP_SYSTIMER_CTRL {
        unsafe { <HP_SYSTIMER_CTRL>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - hp_zero_det read/write control register"]
    #[inline(always)]
    pub const fn hp_zero_det_ctrl(self) -> HP_ZERO_DET_CTRL {
        unsafe { <HP_ZERO_DET_CTRL>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - hp_cordic read/write control register"]
    #[inline(always)]
    pub const fn hp_cordic_ctrl(self) -> HP_CORDIC_CTRL {
        unsafe { <HP_CORDIC_CTRL>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - hp_ledc1 read/write control register"]
    #[inline(always)]
    pub const fn hp_ledc1_ctrl(self) -> HP_LEDC1_CTRL {
        unsafe { <HP_LEDC1_CTRL>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - hp_pcnt1 read/write control register"]
    #[inline(always)]
    pub const fn hp_pcnt1_ctrl(self) -> HP_PCNT1_CTRL {
        unsafe { <HP_PCNT1_CTRL>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - hp_timer_group0 read/write control register"]
    #[inline(always)]
    pub const fn hp_timer_group0_ctrl(self) -> HP_TIMER_GROUP0_CTRL {
        unsafe { <HP_TIMER_GROUP0_CTRL>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - hp_timer_group1 read/write control register"]
    #[inline(always)]
    pub const fn hp_timer_group1_ctrl(self) -> HP_TIMER_GROUP1_CTRL {
        unsafe { <HP_TIMER_GROUP1_CTRL>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - hp_iomux read/write control register"]
    #[inline(always)]
    pub const fn hp_iomux_ctrl(self) -> HP_IOMUX_CTRL {
        unsafe { <HP_IOMUX_CTRL>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - hp_mspi_padctrl read/write control register"]
    #[inline(always)]
    pub const fn hp_mspi_padctrl_ctrl(self) -> HP_MSPI_PADCTRL_CTRL {
        unsafe { <HP_MSPI_PADCTRL_CTRL>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - hp_intrmtx read/write control register"]
    #[inline(always)]
    pub const fn hp_intrmtx_ctrl(self) -> HP_INTRMTX_CTRL {
        unsafe { <HP_INTRMTX_CTRL>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - hp_sys_reg read/write control register"]
    #[inline(always)]
    pub const fn hp_sys_reg_ctrl(self) -> HP_SYS_REG_CTRL {
        unsafe { <HP_SYS_REG_CTRL>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - hp_clkrst read/write control register"]
    #[inline(always)]
    pub const fn hp_clkrst_ctrl(self) -> HP_CLKRST_CTRL {
        unsafe { <HP_CLKRST_CTRL>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - cnnt_pad_ctrl read/write control register"]
    #[inline(always)]
    pub const fn cnnt_pad_ctrl_ctrl(self) -> CNNT_PAD_CTRL_CTRL {
        unsafe { <CNNT_PAD_CTRL_CTRL>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - hp_alive_sys_reg read/write control register"]
    #[inline(always)]
    pub const fn hp_alive_sys_reg_ctrl(self) -> HP_ALIVE_SYS_REG_CTRL {
        unsafe { <HP_ALIVE_SYS_REG_CTRL>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - hp_peri1_pms read/write control register"]
    #[inline(always)]
    pub const fn hp_peri1_pms_ctrl(self) -> HP_PERI1_PMS_CTRL {
        unsafe { <HP_PERI1_PMS_CTRL>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x200 - HP_PERI1 PMS configuration & info register"]
    #[inline(always)]
    pub const fn hp_peri1_0(self) -> HP_PERI1_0 {
        unsafe { <HP_PERI1_0>::from_ptr(self.ptr.wrapping_add(512).cast()) }
    }
    #[doc = "0x204 - HP_PERI1 PMS exception addr record register"]
    #[inline(always)]
    pub const fn hp_peri1_1(self) -> HP_PERI1_1 {
        unsafe { <HP_PERI1_1>::from_ptr(self.ptr.wrapping_add(516).cast()) }
    }
    #[doc = "0x300 - APM interrupt enable register"]
    #[inline(always)]
    pub const fn int_en(self) -> INT_EN {
        unsafe { <INT_EN>::from_ptr(self.ptr.wrapping_add(768).cast()) }
    }
    #[doc = "0xff0 - Clock gating register"]
    #[inline(always)]
    pub const fn bus_err_conf(self) -> BUS_ERR_CONF {
        unsafe { <BUS_ERR_CONF>::from_ptr(self.ptr.wrapping_add(4080).cast()) }
    }
    #[doc = "0xff8 - Clock gating register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(4088).cast()) }
    }
    #[doc = "0xffc - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(4092).cast()) }
    }
}
#[doc = "hp_usbotg_phy read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_usbotg_phy_ctrl::R), [`W`](hp_usbotg_phy_ctrl::W)."]
pub type HP_USBOTG_PHY_CTRL = crate::Reg<hp_usbotg_phy_ctrl::HP_USBOTG_PHY_CTRL_SPEC>;
#[doc = "hp_usbotg_phy read/write control register"]
pub mod hp_usbotg_phy_ctrl;
#[doc = "hp_mcpwm0 read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_mcpwm0_ctrl::R), [`W`](hp_mcpwm0_ctrl::W)."]
pub type HP_MCPWM0_CTRL = crate::Reg<hp_mcpwm0_ctrl::HP_MCPWM0_CTRL_SPEC>;
#[doc = "hp_mcpwm0 read/write control register"]
pub mod hp_mcpwm0_ctrl;
#[doc = "hp_mcpwm1 read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_mcpwm1_ctrl::R), [`W`](hp_mcpwm1_ctrl::W)."]
pub type HP_MCPWM1_CTRL = crate::Reg<hp_mcpwm1_ctrl::HP_MCPWM1_CTRL_SPEC>;
#[doc = "hp_mcpwm1 read/write control register"]
pub mod hp_mcpwm1_ctrl;
#[doc = "hp_mcpwm2 read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_mcpwm2_ctrl::R), [`W`](hp_mcpwm2_ctrl::W)."]
pub type HP_MCPWM2_CTRL = crate::Reg<hp_mcpwm2_ctrl::HP_MCPWM2_CTRL_SPEC>;
#[doc = "hp_mcpwm2 read/write control register"]
pub mod hp_mcpwm2_ctrl;
#[doc = "hp_mcpwm3 read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_mcpwm3_ctrl::R), [`W`](hp_mcpwm3_ctrl::W)."]
pub type HP_MCPWM3_CTRL = crate::Reg<hp_mcpwm3_ctrl::HP_MCPWM3_CTRL_SPEC>;
#[doc = "hp_mcpwm3 read/write control register"]
pub mod hp_mcpwm3_ctrl;
#[doc = "hp_i2c0 read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_i2c0_ctrl::R), [`W`](hp_i2c0_ctrl::W)."]
pub type HP_I2C0_CTRL = crate::Reg<hp_i2c0_ctrl::HP_I2C0_CTRL_SPEC>;
#[doc = "hp_i2c0 read/write control register"]
pub mod hp_i2c0_ctrl;
#[doc = "hp_i2c1 read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_i2c1_ctrl::R), [`W`](hp_i2c1_ctrl::W)."]
pub type HP_I2C1_CTRL = crate::Reg<hp_i2c1_ctrl::HP_I2C1_CTRL_SPEC>;
#[doc = "hp_i2c1 read/write control register"]
pub mod hp_i2c1_ctrl;
#[doc = "hp_i2s0 read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_i2s0_ctrl::R), [`W`](hp_i2s0_ctrl::W)."]
pub type HP_I2S0_CTRL = crate::Reg<hp_i2s0_ctrl::HP_I2S0_CTRL_SPEC>;
#[doc = "hp_i2s0 read/write control register"]
pub mod hp_i2s0_ctrl;
#[doc = "hp_i2s1 read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_i2s1_ctrl::R), [`W`](hp_i2s1_ctrl::W)."]
pub type HP_I2S1_CTRL = crate::Reg<hp_i2s1_ctrl::HP_I2S1_CTRL_SPEC>;
#[doc = "hp_i2s1 read/write control register"]
pub mod hp_i2s1_ctrl;
#[doc = "hp_pcnt0 read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_pcnt0_ctrl::R), [`W`](hp_pcnt0_ctrl::W)."]
pub type HP_PCNT0_CTRL = crate::Reg<hp_pcnt0_ctrl::HP_PCNT0_CTRL_SPEC>;
#[doc = "hp_pcnt0 read/write control register"]
pub mod hp_pcnt0_ctrl;
#[doc = "hp_uart0 read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_uart0_ctrl::R), [`W`](hp_uart0_ctrl::W)."]
pub type HP_UART0_CTRL = crate::Reg<hp_uart0_ctrl::HP_UART0_CTRL_SPEC>;
#[doc = "hp_uart0 read/write control register"]
pub mod hp_uart0_ctrl;
#[doc = "hp_uart1 read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_uart1_ctrl::R), [`W`](hp_uart1_ctrl::W)."]
pub type HP_UART1_CTRL = crate::Reg<hp_uart1_ctrl::HP_UART1_CTRL_SPEC>;
#[doc = "hp_uart1 read/write control register"]
pub mod hp_uart1_ctrl;
#[doc = "hp_uart2 read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_uart2_ctrl::R), [`W`](hp_uart2_ctrl::W)."]
pub type HP_UART2_CTRL = crate::Reg<hp_uart2_ctrl::HP_UART2_CTRL_SPEC>;
#[doc = "hp_uart2 read/write control register"]
pub mod hp_uart2_ctrl;
#[doc = "hp_uart3 read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_uart3_ctrl::R), [`W`](hp_uart3_ctrl::W)."]
pub type HP_UART3_CTRL = crate::Reg<hp_uart3_ctrl::HP_UART3_CTRL_SPEC>;
#[doc = "hp_uart3 read/write control register"]
pub mod hp_uart3_ctrl;
#[doc = "hp_parlio read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_parlio_ctrl::R), [`W`](hp_parlio_ctrl::W)."]
pub type HP_PARLIO_CTRL = crate::Reg<hp_parlio_ctrl::HP_PARLIO_CTRL_SPEC>;
#[doc = "hp_parlio read/write control register"]
pub mod hp_parlio_ctrl;
#[doc = "hp_gpspi2 read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_gpspi2_ctrl::R), [`W`](hp_gpspi2_ctrl::W)."]
pub type HP_GPSPI2_CTRL = crate::Reg<hp_gpspi2_ctrl::HP_GPSPI2_CTRL_SPEC>;
#[doc = "hp_gpspi2 read/write control register"]
pub mod hp_gpspi2_ctrl;
#[doc = "hp_gpspi3 read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_gpspi3_ctrl::R), [`W`](hp_gpspi3_ctrl::W)."]
pub type HP_GPSPI3_CTRL = crate::Reg<hp_gpspi3_ctrl::HP_GPSPI3_CTRL_SPEC>;
#[doc = "hp_gpspi3 read/write control register"]
pub mod hp_gpspi3_ctrl;
#[doc = "hp_usbdevice read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_usbdevice_ctrl::R), [`W`](hp_usbdevice_ctrl::W)."]
pub type HP_USBDEVICE_CTRL = crate::Reg<hp_usbdevice_ctrl::HP_USBDEVICE_CTRL_SPEC>;
#[doc = "hp_usbdevice read/write control register"]
pub mod hp_usbdevice_ctrl;
#[doc = "hp_ledc0 read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_ledc0_ctrl::R), [`W`](hp_ledc0_ctrl::W)."]
pub type HP_LEDC0_CTRL = crate::Reg<hp_ledc0_ctrl::HP_LEDC0_CTRL_SPEC>;
#[doc = "hp_ledc0 read/write control register"]
pub mod hp_ledc0_ctrl;
#[doc = "hp_etm read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_etm_ctrl::R), [`W`](hp_etm_ctrl::W)."]
pub type HP_ETM_CTRL = crate::Reg<hp_etm_ctrl::HP_ETM_CTRL_SPEC>;
#[doc = "hp_etm read/write control register"]
pub mod hp_etm_ctrl;
#[doc = "hp_twai0 read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_twai0_ctrl::R), [`W`](hp_twai0_ctrl::W)."]
pub type HP_TWAI0_CTRL = crate::Reg<hp_twai0_ctrl::HP_TWAI0_CTRL_SPEC>;
#[doc = "hp_twai0 read/write control register"]
pub mod hp_twai0_ctrl;
#[doc = "hp_twai1 read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_twai1_ctrl::R), [`W`](hp_twai1_ctrl::W)."]
pub type HP_TWAI1_CTRL = crate::Reg<hp_twai1_ctrl::HP_TWAI1_CTRL_SPEC>;
#[doc = "hp_twai1 read/write control register"]
pub mod hp_twai1_ctrl;
#[doc = "hp_lcdcam read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_lcdcam_ctrl::R), [`W`](hp_lcdcam_ctrl::W)."]
pub type HP_LCDCAM_CTRL = crate::Reg<hp_lcdcam_ctrl::HP_LCDCAM_CTRL_SPEC>;
#[doc = "hp_lcdcam read/write control register"]
pub mod hp_lcdcam_ctrl;
#[doc = "hp_uhci read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_uhci_ctrl::R), [`W`](hp_uhci_ctrl::W)."]
pub type HP_UHCI_CTRL = crate::Reg<hp_uhci_ctrl::HP_UHCI_CTRL_SPEC>;
#[doc = "hp_uhci read/write control register"]
pub mod hp_uhci_ctrl;
#[doc = "hp_systimer read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_systimer_ctrl::R), [`W`](hp_systimer_ctrl::W)."]
pub type HP_SYSTIMER_CTRL = crate::Reg<hp_systimer_ctrl::HP_SYSTIMER_CTRL_SPEC>;
#[doc = "hp_systimer read/write control register"]
pub mod hp_systimer_ctrl;
#[doc = "hp_zero_det read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_zero_det_ctrl::R), [`W`](hp_zero_det_ctrl::W)."]
pub type HP_ZERO_DET_CTRL = crate::Reg<hp_zero_det_ctrl::HP_ZERO_DET_CTRL_SPEC>;
#[doc = "hp_zero_det read/write control register"]
pub mod hp_zero_det_ctrl;
#[doc = "hp_cordic read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_cordic_ctrl::R), [`W`](hp_cordic_ctrl::W)."]
pub type HP_CORDIC_CTRL = crate::Reg<hp_cordic_ctrl::HP_CORDIC_CTRL_SPEC>;
#[doc = "hp_cordic read/write control register"]
pub mod hp_cordic_ctrl;
#[doc = "hp_ledc1 read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_ledc1_ctrl::R), [`W`](hp_ledc1_ctrl::W)."]
pub type HP_LEDC1_CTRL = crate::Reg<hp_ledc1_ctrl::HP_LEDC1_CTRL_SPEC>;
#[doc = "hp_ledc1 read/write control register"]
pub mod hp_ledc1_ctrl;
#[doc = "hp_pcnt1 read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_pcnt1_ctrl::R), [`W`](hp_pcnt1_ctrl::W)."]
pub type HP_PCNT1_CTRL = crate::Reg<hp_pcnt1_ctrl::HP_PCNT1_CTRL_SPEC>;
#[doc = "hp_pcnt1 read/write control register"]
pub mod hp_pcnt1_ctrl;
#[doc = "hp_timer_group0 read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_timer_group0_ctrl::R), [`W`](hp_timer_group0_ctrl::W)."]
pub type HP_TIMER_GROUP0_CTRL = crate::Reg<hp_timer_group0_ctrl::HP_TIMER_GROUP0_CTRL_SPEC>;
#[doc = "hp_timer_group0 read/write control register"]
pub mod hp_timer_group0_ctrl;
#[doc = "hp_timer_group1 read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_timer_group1_ctrl::R), [`W`](hp_timer_group1_ctrl::W)."]
pub type HP_TIMER_GROUP1_CTRL = crate::Reg<hp_timer_group1_ctrl::HP_TIMER_GROUP1_CTRL_SPEC>;
#[doc = "hp_timer_group1 read/write control register"]
pub mod hp_timer_group1_ctrl;
#[doc = "hp_iomux read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_iomux_ctrl::R), [`W`](hp_iomux_ctrl::W)."]
pub type HP_IOMUX_CTRL = crate::Reg<hp_iomux_ctrl::HP_IOMUX_CTRL_SPEC>;
#[doc = "hp_iomux read/write control register"]
pub mod hp_iomux_ctrl;
#[doc = "hp_mspi_padctrl read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_mspi_padctrl_ctrl::R), [`W`](hp_mspi_padctrl_ctrl::W)."]
pub type HP_MSPI_PADCTRL_CTRL = crate::Reg<hp_mspi_padctrl_ctrl::HP_MSPI_PADCTRL_CTRL_SPEC>;
#[doc = "hp_mspi_padctrl read/write control register"]
pub mod hp_mspi_padctrl_ctrl;
#[doc = "hp_intrmtx read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_intrmtx_ctrl::R), [`W`](hp_intrmtx_ctrl::W)."]
pub type HP_INTRMTX_CTRL = crate::Reg<hp_intrmtx_ctrl::HP_INTRMTX_CTRL_SPEC>;
#[doc = "hp_intrmtx read/write control register"]
pub mod hp_intrmtx_ctrl;
#[doc = "hp_sys_reg read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_sys_reg_ctrl::R), [`W`](hp_sys_reg_ctrl::W)."]
pub type HP_SYS_REG_CTRL = crate::Reg<hp_sys_reg_ctrl::HP_SYS_REG_CTRL_SPEC>;
#[doc = "hp_sys_reg read/write control register"]
pub mod hp_sys_reg_ctrl;
#[doc = "hp_clkrst read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_clkrst_ctrl::R), [`W`](hp_clkrst_ctrl::W)."]
pub type HP_CLKRST_CTRL = crate::Reg<hp_clkrst_ctrl::HP_CLKRST_CTRL_SPEC>;
#[doc = "hp_clkrst read/write control register"]
pub mod hp_clkrst_ctrl;
#[doc = "cnnt_pad_ctrl read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](cnnt_pad_ctrl_ctrl::R), [`W`](cnnt_pad_ctrl_ctrl::W)."]
pub type CNNT_PAD_CTRL_CTRL = crate::Reg<cnnt_pad_ctrl_ctrl::CNNT_PAD_CTRL_CTRL_SPEC>;
#[doc = "cnnt_pad_ctrl read/write control register"]
pub mod cnnt_pad_ctrl_ctrl;
#[doc = "hp_alive_sys_reg read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_alive_sys_reg_ctrl::R), [`W`](hp_alive_sys_reg_ctrl::W)."]
pub type HP_ALIVE_SYS_REG_CTRL = crate::Reg<hp_alive_sys_reg_ctrl::HP_ALIVE_SYS_REG_CTRL_SPEC>;
#[doc = "hp_alive_sys_reg read/write control register"]
pub mod hp_alive_sys_reg_ctrl;
#[doc = "hp_peri1_pms read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_peri1_pms_ctrl::R), [`W`](hp_peri1_pms_ctrl::W)."]
pub type HP_PERI1_PMS_CTRL = crate::Reg<hp_peri1_pms_ctrl::HP_PERI1_PMS_CTRL_SPEC>;
#[doc = "hp_peri1_pms read/write control register"]
pub mod hp_peri1_pms_ctrl;
#[doc = "HP_PERI1 PMS configuration & info register\n\nRead-write, reset value `0`. Fields: [`R`](hp_peri1_0::R), [`W`](hp_peri1_0::W)."]
pub type HP_PERI1_0 = crate::Reg<hp_peri1_0::HP_PERI1_0_SPEC>;
#[doc = "HP_PERI1 PMS configuration & info register"]
pub mod hp_peri1_0;
#[doc = "HP_PERI1 PMS exception addr record register\n\nRead-only, reset value `0x2000_0000`. Fields: [`R`](hp_peri1_1::R)."]
pub type HP_PERI1_1 = crate::Reg<hp_peri1_1::HP_PERI1_1_SPEC>;
#[doc = "HP_PERI1 PMS exception addr record register"]
pub mod hp_peri1_1;
#[doc = "APM interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](int_en::R), [`W`](int_en::W)."]
pub type INT_EN = crate::Reg<int_en::INT_EN_SPEC>;
#[doc = "APM interrupt enable register"]
pub mod int_en;
#[doc = "Clock gating register\n\nRead-write, reset value `0`. Fields: [`R`](bus_err_conf::R), [`W`](bus_err_conf::W)."]
pub type BUS_ERR_CONF = crate::Reg<bus_err_conf::BUS_ERR_CONF_SPEC>;
#[doc = "Clock gating register"]
pub mod bus_err_conf;
#[doc = "Clock gating register\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "Clock gating register"]
pub mod clock_gate;
#[doc = "Version control register\n\nRead-write, reset value `0x0250_9220`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "Version control register"]
pub mod date;
