--
--Storm Access, Endless
--scripted by Zedja
--Skill of the "Code Talker" boss, with the rules of the boss duels
local s,id=GetID()
local SET_CODE_TALKER=0x101
local DECK_SIZE=40
local EXTRA_SIZE=15
local HAND_SIZE=5
local MAX_LP_LOSS=8000
local LP_STEP=4000
--A random place that is neither the top nor the bottom, without a shuffle. An older engine shuffles the Deck instead
local SEQ_DECKRANDOM=16
--Added to the Extra Deck during the duel, with those that it starts with
s.extra_pool={5043010,16926971,21065189,21637210,30342076,59859086,64211118,68934651,78084378}
s.listed_series={SET_CODE_TALKER}
function s.initial_effect(c)
	local e1=Effect.CreateEffect(c)
	e1:SetType(EFFECT_TYPE_FIELD+EFFECT_TYPE_CONTINUOUS)
	e1:SetProperty(EFFECT_FLAG_UNCOPYABLE+EFFECT_FLAG_CANNOT_DISABLE)
	e1:SetCode(EVENT_STARTUP)
	e1:SetRange(0x5f)
	e1:SetOperation(s.startup)
	c:RegisterEffect(e1)
end
function s.startup(e,tp,eg,ep,ev,re,r,rp)
	aux.SetSkillOp(2)(e,tp,eg,ep,ev,re,r,rp)
	--Face-up, so that the opponent can read the rules
	Duel.Hint(HINT_SKILL_FLIP,tp,id|(1<<32))
	--A duel has one boss
	if s.boss then return end
	s.boss=s.seat(tp)
	s.used_wins={}
	s.last_lp,s.lp_lost,s.summons=Duel.GetLP(tp),0,0
	s.set_deck_rules(tp)
	s.set_lp_rules(tp)
	s.set_skill(e:GetHandler(),tp)
end
--With several players against the boss, a player is a different number in the effects of each of them.
--The boss is kept as the seat that never changes
function s.seat(p)
	return Seat and Seat.Decode(p) or p
end
function s.number(seat)
	return Seat and Seat.Encode(seat) or seat
end
function s.is_boss(p)
	if Seat and p==1 and Seat.Self()==s.boss then return false end
	return s.seat(p)==s.boss
end
function s.tell(msg)
	for _,seat in ipairs(Seat and Seat.Players() or {0,1}) do
		Duel.Hint(HINT_MESSAGE,s.number(seat),msg)
	end
end
function s.boss_effect(typ,code,op,con)
	local e=Effect.GlobalEffect()
	e:SetType(typ)
	e:SetCode(code)
	if typ==EFFECT_TYPE_FIELD then
		e:SetProperty(EFFECT_FLAG_PLAYER_TARGET)
		e:SetTargetRange(1,0)
		if op then e:SetValue(op) end
	else
		e:SetOperation(op)
	end
	if con then e:SetCondition(con) end
	Duel.RegisterEffect(e,s.number(s.boss))
	return e
end

--The Deck and the Extra Deck of the boss do not end

function s.codes(g)
	local codes={}
	for tc in g:Iter() do
		table.insert(codes,tc:GetOriginalCode())
	end
	--The order would tell where the cards are
	table.sort(codes)
	return codes
end
function s.set_deck_rules(tp)
	s.main_list=s.codes(Duel.GetFieldGroup(tp,LOCATION_DECK|LOCATION_HAND,0))
	s.extra_list=s.codes(Duel.GetFieldGroup(tp,LOCATION_EXTRA,0))
	local known={}
	for _,code in ipairs(s.extra_list) do known[code]=true end
	for _,code in ipairs(s.extra_pool) do
		if not known[code] then table.insert(s.extra_list,code) end
	end
	--Checked when no Chain resolves
	s.boss_effect(EFFECT_TYPE_FIELD+EFFECT_TYPE_CONTINUOUS,EVENT_ADJUST,s.refill,s.refillcon)
	s.boss_effect(EFFECT_TYPE_FIELD,EFFECT_DRAW_COUNT,function()
		return math.max(1,HAND_SIZE-Duel.GetFieldGroupCount(s.number(s.boss),LOCATION_HAND,0))
	end)
	s.boss_effect(EFFECT_TYPE_FIELD,EFFECT_CANNOT_LOSE_DECK)
end
function s.missing(loc,size)
	--No more than the whole Deck in one turn, so that nothing can go on forever
	local added=Duel.GetTurnCount()==s.refill_turn and s.added[loc] or 0
	return math.min(size-Duel.GetMatchingGroupCount(Card.IsFacedown,s.number(s.boss),loc,0,nil),size-added)
end
function s.refillcon(e,tp,eg,ep,ev,re,r,rp)
	return s.missing(LOCATION_DECK,DECK_SIZE)>0 or s.missing(LOCATION_EXTRA,EXTRA_SIZE)>0
end
function s.refill(e,tp,eg,ep,ev,re,r,rp)
	if Duel.GetTurnCount()~=s.refill_turn then
		s.refill_turn=Duel.GetTurnCount()
		s.added={[LOCATION_DECK]=0,[LOCATION_EXTRA]=0}
	end
	s.refill_deck(LOCATION_DECK,DECK_SIZE,s.main_list)
	s.refill_deck(LOCATION_EXTRA,EXTRA_SIZE,s.extra_list)
end
function s.refill_deck(loc,size,list)
	local count=s.missing(loc,size)
	if count<=0 then return end
	--The cards of the list that are not there now
	local there={}
	for _,code in ipairs(s.codes(Duel.GetFieldGroup(s.number(s.boss),loc,0))) do
		there[code]=(there[code] or 0)+1
	end
	local pool={}
	for _,code in ipairs(list) do
		if (there[code] or 0)>0 then
			there[code]=there[code]-1
		else
			table.insert(pool,code)
		end
	end
	for i=1,count do
		local code=#pool>0 and table.remove(pool,Duel.GetRandomNumber(1,#pool)) or list[Duel.GetRandomNumber(1,#list)]
		Duel.SendtoDeck(Duel.CreateToken(s.number(s.boss),code),nil,SEQ_DECKRANDOM,REASON_RULE)
		s.added[loc]=s.added[loc]+1
	end
end

--An effect that wins the duel deals 8000 damage to the boss, once for each of them. One effect takes 8000 LP at most

function s.set_lp_rules(tp)
	s.boss_effect(EFFECT_TYPE_FIELD,EFFECT_CHANGE_DAMAGE,function(e,re,val,r,rp,rc)
		return r&REASON_EFFECT>0 and math.min(val,MAX_LP_LOSS) or val
	end)
	local setlp,win=Duel.SetLP,Duel.Win
	function Duel.SetLP(p,lp,...)
		if s.is_boss(p) then lp=math.max(lp,Duel.GetLP(p)-MAX_LP_LOSS) end
		return setlp(p,lp,...)
	end
	function Duel.Win(p,reason,...)
		if p==PLAYER_NONE or s.is_boss(p) then return win(p,reason,...) end
		local key=tostring(reason)
		if s.used_wins[key] then return end
		s.used_wins[key]=true
		s.tell(aux.Stringid(id,1))
		Duel.Damage(s.number(s.boss),MAX_LP_LOSS,REASON_RULE)
	end
end

--"Storm Access, Endless"

function s.set_skill(c,tp)
	s.boss_effect(EFFECT_TYPE_FIELD+EFFECT_TYPE_CONTINUOUS,EVENT_ADJUST,s.count_lp,function() return Duel.GetLP(s.number(s.boss))~=s.last_lp end)
	s.boss_effect(EFFECT_TYPE_FIELD+EFFECT_TYPE_CONTINUOUS,EVENT_PHASE_START+PHASE_MAIN1,s.spop,s.spcon)
	--Tells the players that the Skill is ready
	local e1=Effect.GlobalEffect()
	e1:SetDescription(aux.Stringid(id,0))
	e1:SetType(EFFECT_TYPE_FIELD+EFFECT_TYPE_CONTINUOUS)
	e1:SetCode(EVENT_ADJUST)
	e1:SetCondition(function() return s.ready() and not s.told end)
	e1:SetOperation(function()
		s.told=true
		s.tell(aux.Stringid(id,0))
	end)
	Duel.RegisterEffect(e1,tp)
end
function s.count_lp(e,tp,eg,ep,ev,re,r,rp)
	local lp=Duel.GetLP(s.number(s.boss))
	s.lp_lost=s.lp_lost+math.max(0,s.last_lp-lp)
	s.last_lp=lp
end
function s.ready()
	return s.lp_lost//LP_STEP>s.summons
end
function s.spfilter(c,e,tp)
	return c:IsSetCard(SET_CODE_TALKER) and c:IsLinkMonster() and Duel.GetLocationCountFromEx(tp,tp,nil,c)>0
		and c:IsCanBeSpecialSummoned(e,0,tp,true,false)
end
function s.spcon(e,tp,eg,ep,ev,re,r,rp)
	return Duel.IsTurnPlayer(s.number(s.boss)) and s.ready() and Duel.IsExistingMatchingCard(s.spfilter,s.number(s.boss),LOCATION_EXTRA,0,1,nil,e,s.number(s.boss))
end
function s.spop(e,tp,eg,ep,ev,re,r,rp)
	local tc=Duel.GetMatchingGroup(s.spfilter,s.number(s.boss),LOCATION_EXTRA,0,nil,e,s.number(s.boss)):RandomSelect(s.number(s.boss),1):GetFirst()
	if not tc then return end
	s.summons=s.summons+1
	s.told=false
	Duel.Hint(HINT_CARD,0,id)
	Duel.SpecialSummon(tc,0,s.number(s.boss),s.number(s.boss),true,false,POS_FACEUP)
end
